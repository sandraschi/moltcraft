//! Token-by-token streaming LLM client (Ollama NDJSON + OpenAI-compatible SSE) with cancellation.

use craft_ai_ui::complete_live;
use craft_ai_ui::craft_ai_core::CraftAiConfig;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    Done,
    Cancelled,
    Error(String),
}

enum StreamBackend {
    Ollama(String),
    OpenAiCompat {
        url: String,
        api_key: Option<String>,
    },
    Fallback,
}

fn resolve_backend(cfg: &CraftAiConfig) -> Result<StreamBackend, String> {
    let provider = cfg.provider.trim().to_ascii_lowercase();
    let ov = cfg.endpoint_override.trim().trim_end_matches('/');
    match provider.as_str() {
        "local" | "ollama" => {
            let base = if !ov.is_empty() {
                ov.to_string()
            } else {
                cfg.ollama_endpoint.trim().trim_end_matches('/').to_string()
            };
            let base = if base.is_empty() {
                "http://127.0.0.1:11434".to_string()
            } else {
                base
            };
            Ok(StreamBackend::Ollama(format!("{base}/api/chat")))
        }
        "lmstudio" => {
            let base = if !ov.is_empty() {
                ov.to_string()
            } else {
                cfg.lmstudio_endpoint
                    .trim()
                    .trim_end_matches('/')
                    .to_string()
            };
            let base = if base.is_empty() {
                "http://127.0.0.1:1234".to_string()
            } else {
                base
            };
            let url = if base.ends_with("/v1") {
                format!("{base}/chat/completions")
            } else {
                format!("{base}/v1/chat/completions")
            };
            Ok(StreamBackend::OpenAiCompat { url, api_key: None })
        }
        "openai" => Ok(StreamBackend::OpenAiCompat {
            url: if !ov.is_empty() {
                format!("{ov}/chat/completions")
            } else {
                "https://api.openai.com/v1/chat/completions".to_string()
            },
            api_key: non_empty(&cfg.openai_api_key),
        }),
        "deepseek" => Ok(StreamBackend::OpenAiCompat {
            url: if !ov.is_empty() {
                format!("{ov}/chat/completions")
            } else {
                "https://api.deepseek.com/v1/chat/completions".to_string()
            },
            api_key: non_empty(&cfg.deepseek_api_key),
        }),
        "openrouter" => Ok(StreamBackend::OpenAiCompat {
            url: if !ov.is_empty() {
                format!("{ov}/chat/completions")
            } else {
                "https://openrouter.ai/api/v1/chat/completions".to_string()
            },
            api_key: non_empty(&cfg.openrouter_api_key),
        }),
        "meta" => Ok(StreamBackend::OpenAiCompat {
            url: if !ov.is_empty() {
                format!("{ov}/chat/completions")
            } else {
                "https://api.llama.com/compat/v1/chat/completions".to_string()
            },
            api_key: non_empty(&cfg.meta_api_key),
        }),
        "custom" => {
            let base = if !ov.is_empty() {
                ov.to_string()
            } else {
                cfg.custom_endpoint.trim().trim_end_matches('/').to_string()
            };
            if base.is_empty() {
                return Err("custom provider requires an endpoint in LLM Settings".to_string());
            }
            let url = if base.ends_with("/chat/completions") {
                base
            } else {
                format!("{base}/chat/completions")
            };
            Ok(StreamBackend::OpenAiCompat {
                url,
                api_key: non_empty(&cfg.custom_api_key),
            })
        }
        _ => Ok(StreamBackend::Fallback),
    }
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn build_messages(system: &str, history: &[(String, String)]) -> Vec<Value> {
    let mut msgs = Vec::with_capacity(history.len() + 1);
    if !system.trim().is_empty() {
        msgs.push(json!({ "role": "system", "content": system }));
    }
    for (role, text) in history {
        let r = if role == "user" { "user" } else { "assistant" };
        msgs.push(json!({ "role": r, "content": text }));
    }
    msgs
}

/// Parse one Ollama NDJSON streaming line. Returns `Ok(Some(delta))`, `Ok(None)` on empty/done.
pub(crate) fn parse_ollama_ndjson_line(line: &str) -> Result<(Option<String>, bool), String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok((None, false));
    }
    let v: Value = serde_json::from_str(trimmed).map_err(|e| format!("bad ollama chunk: {e}"))?;
    if let Some(err) = v.get("error").and_then(|e| e.as_str()) {
        return Err(err.to_string());
    }
    let done = v.get("done").and_then(|d| d.as_bool()).unwrap_or(false);
    let delta = v
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    Ok((delta, done))
}

/// Parse one OpenAI-compatible SSE line. Returns `(delta, is_done)`.
pub(crate) fn parse_openai_sse_line(line: &str) -> Result<(Option<String>, bool), String> {
    let trimmed = line.trim();
    let Some(data) = trimmed.strip_prefix("data:") else {
        return Ok((None, false));
    };
    let payload = data.trim();
    if payload.is_empty() {
        return Ok((None, false));
    }
    if payload == "[DONE]" {
        return Ok((None, true));
    }
    let v: Value = serde_json::from_str(payload).map_err(|e| format!("bad sse chunk: {e}"))?;
    if let Some(err) = v
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
    {
        return Err(err.to_string());
    }
    let delta = v
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("delta"))
        .and_then(|d| d.get("content"))
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let done = v
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("finish_reason"))
        .and_then(|f| f.as_str())
        .is_some();
    Ok((delta, done))
}

/// Stream a chat completion over `tx`, checking `cancel` between every received line.
pub fn stream_chat(
    cfg: &CraftAiConfig,
    system: &str,
    history: &[(String, String)],
    cancel: &Arc<AtomicBool>,
    tx: &Sender<StreamEvent>,
) {
    let model = cfg.model.trim();
    if model.is_empty() {
        let _ = tx.send(StreamEvent::Error(
            "no model selected -- pick one in LLM Setup".to_string(),
        ));
        return;
    }

    let backend = match resolve_backend(cfg) {
        Ok(b) => b,
        Err(e) => {
            let _ = tx.send(StreamEvent::Error(e));
            return;
        }
    };

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(6))
        .timeout_read(Duration::from_secs(90))
        .build();

    match backend {
        StreamBackend::Ollama(url) => {
            let body = json!({
                "model": model,
                "messages": build_messages(system, history),
                "stream": true,
                "options": { "num_predict": 1024 }
            });
            let resp = match agent.post(&url).send_json(body) {
                Ok(r) => r,
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(format!("ollama stream failed: {e}")));
                    return;
                }
            };
            let reader = BufReader::new(resp.into_reader());
            for line_res in reader.lines() {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(StreamEvent::Cancelled);
                    return;
                }
                let line = match line_res {
                    Ok(l) => l,
                    Err(e) => {
                        let _ = tx.send(StreamEvent::Error(format!("stream read error: {e}")));
                        return;
                    }
                };
                match parse_ollama_ndjson_line(&line) {
                    Ok((Some(delta), done)) => {
                        let _ = tx.send(StreamEvent::Delta(delta));
                        if done {
                            let _ = tx.send(StreamEvent::Done);
                            return;
                        }
                    }
                    Ok((None, true)) => {
                        let _ = tx.send(StreamEvent::Done);
                        return;
                    }
                    Ok((None, false)) => {}
                    Err(e) => {
                        let _ = tx.send(StreamEvent::Error(e));
                        return;
                    }
                }
            }
            let _ = tx.send(StreamEvent::Done);
        }
        StreamBackend::OpenAiCompat { url, api_key } => {
            let body = json!({
                "model": model,
                "messages": build_messages(system, history),
                "stream": true,
                "max_tokens": 1024
            });
            let mut req = agent.post(&url);
            if let Some(key) = api_key {
                req = req.set("Authorization", &format!("Bearer {key}"));
            }
            let resp = match req.send_json(body) {
                Ok(r) => r,
                Err(e) => {
                    let _ = tx.send(StreamEvent::Error(format!("stream failed: {e}")));
                    return;
                }
            };
            let reader = BufReader::new(resp.into_reader());
            for line_res in reader.lines() {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(StreamEvent::Cancelled);
                    return;
                }
                let line = match line_res {
                    Ok(l) => l,
                    Err(e) => {
                        let _ = tx.send(StreamEvent::Error(format!("stream read error: {e}")));
                        return;
                    }
                };
                match parse_openai_sse_line(&line) {
                    Ok((Some(delta), done)) => {
                        let _ = tx.send(StreamEvent::Delta(delta));
                        if done {
                            let _ = tx.send(StreamEvent::Done);
                            return;
                        }
                    }
                    Ok((None, true)) => {
                        let _ = tx.send(StreamEvent::Done);
                        return;
                    }
                    Ok((None, false)) => {}
                    Err(e) => {
                        let _ = tx.send(StreamEvent::Error(e));
                        return;
                    }
                }
            }
            let _ = tx.send(StreamEvent::Done);
        }
        StreamBackend::Fallback => match complete_live(cfg, system, history) {
            Ok((reply, _ms)) => {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.send(StreamEvent::Cancelled);
                } else {
                    let _ = tx.send(StreamEvent::Delta(reply));
                    let _ = tx.send(StreamEvent::Done);
                }
            }
            Err(e) => {
                let _ = tx.send(StreamEvent::Error(e));
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ollama_ndjson_delta_and_done() {
        let line = r#"{"model":"gemma4:12b","message":{"role":"assistant","content":"Hello "},"done":false}"#;
        let (delta, done) = parse_ollama_ndjson_line(line).ok().unwrap_or((None, false));
        assert_eq!(delta.as_deref(), Some("Hello "));
        assert!(!done);

        let end =
            r#"{"model":"gemma4:12b","message":{"role":"assistant","content":""},"done":true}"#;
        let (delta2, done2) = parse_ollama_ndjson_line(end).ok().unwrap_or((None, false));
        assert!(delta2.is_none());
        assert!(done2);
    }

    #[test]
    fn parses_openai_sse_delta_and_done() {
        let line = r#"data: {"choices":[{"delta":{"content":"world"},"finish_reason":null}]}"#;
        let (delta, done) = parse_openai_sse_line(line).ok().unwrap_or((None, false));
        assert_eq!(delta.as_deref(), Some("world"));
        assert!(!done);

        let end = "data: [DONE]";
        let (delta2, done2) = parse_openai_sse_line(end).ok().unwrap_or((None, false));
        assert!(delta2.is_none());
        assert!(done2);
    }
}
