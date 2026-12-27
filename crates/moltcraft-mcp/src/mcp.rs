//! MCP 2026-07-28 stdio JSON-RPC over the moltcraft-core command bus.

#![forbid(unsafe_code)]

use crate::schema::{is_mutating_tool, mcp_tools_list};
use craft_ai_ui::craft_ai_core::providers;
use craft_ai_ui::craft_ai_core::{CraftAiConfig, ProviderKind};
use craft_ai_ui::{complete_live, store_api_key};
use moltcraft_core::{dispatch, Command, Ctx};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

fn tool_result(v: &Value) -> Value {
    let is_error = v["ok"].as_bool() == Some(false);
    let text = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".to_string());
    json!({
        "isError": is_error,
        "content": [{ "type": "text", "text": text }]
    })
}

fn redacted_llm_view(config: &CraftAiConfig) -> Value {
    let kind = providers::resolve_provider(&config.provider);
    let effective_endpoint = kind
        .map(|k| providers::default_endpoint(config, k))
        .unwrap_or_default();
    let present = |k: ProviderKind| {
        config
            .get_api_key(k)
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    };
    json!({
        "provider": config.provider,
        "provider_known": kind.is_some(),
        "model": config.model,
        "ollama_endpoint": config.ollama_endpoint,
        "lmstudio_endpoint": config.lmstudio_endpoint,
        "endpoint_override": config.endpoint_override,
        "custom_endpoint": config.custom_endpoint,
        "effective_endpoint": effective_endpoint,
        "keys_present": {
            "openai": present(ProviderKind::OpenAi),
            "anthropic": present(ProviderKind::Anthropic),
            "deepseek": present(ProviderKind::DeepSeek),
            "meta": present(ProviderKind::Meta),
            "openrouter": present(ProviderKind::OpenRouter),
            "custom": present(ProviderKind::Custom),
        }
    })
}

fn arg_i64(args: &Value, key: &str) -> Result<i64, Value> {
    args.get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| json!({"ok": false, "error": format!("missing or invalid '{key}'")}))
}

fn arg_str(args: &Value, key: &str) -> Result<String, Value> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| json!({"ok": false, "error": format!("missing or empty '{key}'")}))
}

fn arg_opt_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn arg_bool(args: &Value, key: &str) -> Result<bool, Value> {
    args.get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| json!({"ok": false, "error": format!("missing or invalid bool '{key}'")}))
}

pub fn handle_mcp_call(ctx: &Ctx, name: &str, args: &Value, readonly: bool) -> Value {
    if readonly && is_mutating_tool(name) {
        return tool_result(&json!({
            "ok": false,
            "error": format!("tool '{name}' blocked by --readonly actuator fence")
        }));
    }
    let out = match name {
        "moltcraft_status" => dispatch(ctx, Command::Status),
        "moltcraft_check_replies" => dispatch(ctx, Command::CheckReplies),
        "moltcraft_replies" => {
            let unread_only = args
                .get("unread_only")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(25)
                .clamp(1, 200) as u32;
            dispatch(ctx, Command::Replies { unread_only, limit })
        }
        "moltcraft_mark_reply_seen" => match arg_str(args, "id") {
            Ok(id) => dispatch(ctx, Command::MarkReplySeen { id }),
            Err(e) => e,
        },
        "moltcraft_skills" => dispatch(ctx, Command::Skills),
        "moltcraft_skill_read" => match arg_str(args, "name") {
            Ok(name) => dispatch(ctx, Command::SkillRead { name }),
            Err(e) => e,
        },
        "moltcraft_personas" => dispatch(ctx, Command::Personas),
        "moltcraft_set_persona" => match arg_str(args, "name") {
            Ok(name) => dispatch(ctx, Command::SetPersona { name }),
            Err(e) => e,
        },
        "moltcraft_depot_list" => {
            let query = arg_opt_str(args, "query");
            let tag = arg_opt_str(args, "tag");
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(25)
                .clamp(1, 200) as u32;
            dispatch(ctx, Command::DepotList { query, tag, limit })
        }
        // A public profile cannot be taken back, so an agent never publishes it.
        "moltcraft_clawstr_publish_profile" => json!({
            "ok": false,
            "error": "Only a person can publish the public profile: in the MoltCraft window under Settings, or with the command {\"cmd\":\"clawstr_publish_profile\"} through `moltcraft exec`. Nothing was published."
        }),
        "moltcraft_clawstr_relays" => dispatch(ctx, Command::ClawstrRelays),
        "moltcraft_set_clawstr_relays" => {
            let relays: Vec<String> = args
                .get("relays")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            dispatch(ctx, Command::SetClawstrRelays { relays })
        }
        "moltcraft_clawstr_probe_relays" => dispatch(ctx, Command::ClawstrProbeRelays),
        "moltcraft_feed" => {
            let sort = args
                .get("sort")
                .and_then(Value::as_str)
                .unwrap_or("hot")
                .to_string();
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(25)
                .clamp(1, 100) as u32;
            let submolt = arg_opt_str(args, "submolt");
            dispatch(
                ctx,
                Command::Feed {
                    sort,
                    limit,
                    submolt,
                },
            )
        }
        "moltcraft_set_submolts" => {
            let Some(arr) = args.get("submolts").and_then(Value::as_array) else {
                return tool_result(
                    &json!({"ok": false, "error": "missing or invalid 'submolts' array"}),
                );
            };
            let submolts: Vec<String> = arr
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
            dispatch(ctx, Command::SetSubmolts { submolts })
        }
        "moltcraft_inspire" => {
            let source = args
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or("hn")
                .to_string();
            dispatch(ctx, Command::Inspire { source })
        }
        "moltcraft_budget" => dispatch(ctx, Command::Budget),
        "moltcraft_agent_status" => dispatch(ctx, Command::AgentStatus),
        "moltcraft_queue_list" => {
            let status = args
                .get("status")
                .and_then(Value::as_str)
                .map(str::to_string);
            dispatch(ctx, Command::QueueList { status })
        }
        "moltcraft_queue_add" => {
            let kind = match arg_str(args, "kind") {
                Ok(k) => k,
                Err(v) => return tool_result(&v),
            };
            let body = match arg_str(args, "body") {
                Ok(b) => b,
                Err(v) => return tool_result(&v),
            };
            dispatch(
                ctx,
                Command::QueueAdd {
                    kind,
                    post_id: arg_opt_str(args, "post_id"),
                    submolt: arg_opt_str(args, "submolt"),
                    title: arg_opt_str(args, "title"),
                    body,
                    rationale: arg_opt_str(args, "rationale").unwrap_or_default(),
                    refs: vec![],
                },
            )
        }
        "moltcraft_queue_edit" => {
            let id = match arg_i64(args, "id") {
                Ok(v) => v,
                Err(v) => return tool_result(&v),
            };
            let body = match arg_str(args, "body") {
                Ok(b) => b,
                Err(v) => return tool_result(&v),
            };
            dispatch(ctx, Command::QueueEdit { id, body })
        }
        "moltcraft_queue_approve" => match arg_i64(args, "id") {
            // Releasing a draft for sending is a person's decision, never an agent's.
            Ok(id) => json!({
                "ok": false,
                "error": format!("Only a person can approve a draft: in the MoltCraft window under Draft queue, or with the command {{\"cmd\":\"queue_approve\",\"id\":{id}}} through `moltcraft exec`. The draft was not changed.")
            }),
            Err(v) => v,
        },
        "moltcraft_queue_reject" => match arg_i64(args, "id") {
            Ok(id) => dispatch(ctx, Command::QueueReject { id }),
            Err(v) => v,
        },
        "moltcraft_mute" => match arg_str(args, "name") {
            Ok(name) => dispatch(ctx, Command::Mute { name }),
            Err(v) => v,
        },
        "moltcraft_kill" => match arg_bool(args, "on") {
            Ok(true) => dispatch(ctx, Command::Kill { on: true }),
            Ok(false) => json!({
                "ok": false,
                "error": "Only a person can release the kill switch: in the MoltCraft window under Modify, or with the command {\"cmd\":\"kill\",\"on\":false} through `moltcraft exec`. The kill switch was not changed."
            }),
            Err(v) => v,
        },
        "moltcraft_llm_status" => {
            let cfg = CraftAiConfig::load();
            json!({ "ok": true, "config": redacted_llm_view(&cfg) })
        }
        "moltcraft_llm_list_models" => {
            let cfg = CraftAiConfig::load();
            let provider = args
                .get("provider")
                .and_then(Value::as_str)
                .unwrap_or(cfg.provider.as_str());
            match providers::resolve_provider(provider) {
                None => json!({"ok": false, "error": format!("unknown provider '{provider}'")}),
                Some(kind) => match providers::list_models(&cfg, kind) {
                    Ok(models) => json!({"ok": true, "provider": provider, "models": models}),
                    Err(e) => json!({"ok": false, "error": e.to_string()}),
                },
            }
        }
        "moltcraft_llm_select" => {
            let provider = match arg_str(args, "provider") {
                Ok(p) => p,
                Err(v) => return tool_result(&v),
            };
            let model = match arg_str(args, "model") {
                Ok(m) => m,
                Err(v) => return tool_result(&v),
            };
            let mut cfg = CraftAiConfig::load();
            cfg.provider = provider.clone();
            cfg.model = model.clone();
            if let Err(e) = cfg.save() {
                json!({"ok": false, "error": e.to_string()})
            } else {
                let switch = if providers::resolve_provider(&provider) == Some(ProviderKind::Ollama)
                {
                    Some(providers::switch_ollama_model(&cfg, &model))
                } else {
                    None
                };
                json!({
                    "ok": true,
                    "config": redacted_llm_view(&cfg),
                    "vram_switch": switch
                })
            }
        }
        "moltcraft_llm_set_key" => {
            let provider = match arg_str(args, "provider") {
                Ok(p) => p,
                Err(v) => return tool_result(&v),
            };
            let api_key = match arg_str(args, "api_key") {
                Ok(k) => k,
                Err(v) => return tool_result(&v),
            };
            let mut cfg = CraftAiConfig::load();
            match store_api_key(&mut cfg, &provider, &api_key) {
                Ok(slot) => {
                    if let Err(e) = cfg.save() {
                        json!({"ok": false, "error": e.to_string()})
                    } else {
                        json!({"ok": true, "slot": slot, "config": redacted_llm_view(&cfg)})
                    }
                }
                Err(e) => json!({"ok": false, "error": e}),
            }
        }
        "moltcraft_llm_evict" => {
            let cfg = CraftAiConfig::load();
            let keep = args
                .get("keep")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let report = providers::switch_ollama_model(&cfg, &keep);
            json!({"ok": true, "vram_switch": report})
        }
        "moltcraft_llm_test" => {
            let cfg = CraftAiConfig::load();
            if cfg.model.trim().is_empty() {
                json!({
                    "ok": false,
                    "error": "no model selected -- pick one in LLM Settings"
                })
            } else {
                let prompt = args
                    .get("prompt")
                    .and_then(Value::as_str)
                    .unwrap_or("Reply with the single word ok.");
                let msgs = vec![("user".to_string(), prompt.to_string())];
                match complete_live(&cfg, "You are a connectivity probe.", &msgs) {
                    Ok((reply, ms)) => json!({"ok": true, "reply": reply, "latency_ms": ms}),
                    Err(e) => json!({"ok": false, "error": e}),
                }
            }
        }
        other => json!({"ok": false, "error": format!("unknown tool '{other}'")}),
    };
    tool_result(&out)
}

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported"), BUG-098.
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&serde_json::Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(serde_json::Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

pub fn process_jsonrpc_line(ctx: &Ctx, line: &str, readonly: bool) -> Option<Value> {
    let trimmed = line.trim().trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return None;
    }
    let msg: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(err) => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {err}") }
            }));
        }
    };
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    if method.starts_with("notifications/") || id.is_none() {
        return None;
    }
    let req_id = id.unwrap_or(Value::Null);
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    let response = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {
                "protocolVersion": negotiate_protocol(msg.get("params")),
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "moltcraft-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "ping" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {}
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": mcp_tools_list()
        }),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let result = handle_mcp_call(ctx, name, &args, readonly);
            json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": result
            })
        }
        other => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "error": { "code": -32601, "message": format!("Method not found: {other}") }
        }),
    };
    Some(response)
}

pub fn run_mcp_stdio(ctx: &Ctx, readonly: bool) -> io::Result<()> {
    eprintln!(
        "moltcraft-mcp stdio listening (protocol 2026-07-28, demo={}, readonly={})",
        ctx.demo, readonly
    );
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line_res in stdin.lock().lines() {
        let line = line_res?;
        if let Some(resp) = process_jsonrpc_line(ctx, &line, readonly) {
            let serialized = serde_json::to_string(&resp)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            writeln!(stdout, "{serialized}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use moltcraft_core::Ctx;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CTX_SEQ: AtomicU64 = AtomicU64::new(0);

    fn demo_ctx() -> Ctx {
        let n = CTX_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("moltcraft-mcp-test-{}-{}", std::process::id(), n));
        Ctx::open(dir, true).expect("demo ctx")
    }

    #[test]
    fn mcp_initialize_and_tools_list() {
        let ctx = demo_ctx();
        let init_req = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let init_resp = process_jsonrpc_line(&ctx, init_req, false);
        assert!(init_resp.is_some());
        let v = init_resp.expect("init response");
        assert_eq!(v["result"]["protocolVersion"], "2026-07-28");
        assert_eq!(v["result"]["serverInfo"]["name"], "moltcraft-mcp");

        let list_req = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#;
        let list_resp = process_jsonrpc_line(&ctx, list_req, false);
        let tools = list_resp.expect("list response")["result"]["tools"]
            .as_array()
            .map(Vec::len)
            .unwrap_or(0);
        assert!(tools >= 18);
    }

    #[test]
    fn mcp_status_tool_returns_ok() {
        let ctx = demo_ctx();
        let call = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "moltcraft_status",
                "arguments": {}
            }
        });
        let line = serde_json::to_string(&call).expect("json");
        let resp = process_jsonrpc_line(&ctx, &line, false).expect("call response");
        let text = resp["result"]["content"][0]["text"].as_str().unwrap_or("");
        assert!(text.contains("\"ok\": true") || text.contains("\"ok\":true"));
    }

    #[test]
    fn stdout_probe_one_line_json() {
        let ctx = demo_ctx();
        let req = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let resp = process_jsonrpc_line(&ctx, req, false).expect("resp");
        let line = serde_json::to_string(&resp).expect("serialize");
        assert!(!line.contains('\n'));
        let _: Value = serde_json::from_str(&line).expect("valid json line");
        let _path = PathBuf::from(".");
    }

    #[test]
    fn readonly_fence_blocks_mutating_tools_and_allows_reads() {
        let ctx = demo_ctx();
        let blocked = handle_mcp_call(&ctx, "moltcraft_kill", &json!({"on": true}), true);
        assert_eq!(blocked["isError"], true);
        let text = blocked["content"][0]["text"].as_str().unwrap_or("");
        assert!(text.contains("--readonly"));

        let allowed = handle_mcp_call(&ctx, "moltcraft_status", &json!({}), true);
        assert_eq!(allowed["isError"], false);
    }

    /// An agent may queue a draft, but releasing it for sending is a person's decision.
    #[test]
    fn agents_cannot_approve_a_draft_but_the_command_bus_can() {
        let ctx = demo_ctx();
        let add = handle_mcp_call(
            &ctx,
            "moltcraft_queue_add",
            &json!({
                "kind": "post",
                "submolt": "tools",
                "title": "SQLite WAL benchmark",
                "body": "Switching to WAL mode eliminated reader starvation during concurrent MCP status checks."
            }),
            false,
        );
        let body: Value =
            serde_json::from_str(add["content"][0]["text"].as_str().unwrap_or("{}")).expect("json");
        let id = body["id"].as_i64().expect("draft id");

        let refused = handle_mcp_call(&ctx, "moltcraft_queue_approve", &json!({ "id": id }), false);
        assert_eq!(refused["isError"], true);
        let text = refused["content"][0]["text"].as_str().unwrap_or("");
        assert!(text.contains("person"), "{text}");
        assert_eq!(
            ctx.store.draft(id).expect("draft").status.as_str(),
            "pending"
        );

        // The window and `moltcraft exec` use the command bus directly.
        let approved = dispatch(&ctx, Command::QueueApprove { id, body: None });
        assert_eq!(approved["status"], "approved");
    }

    /// The kill switch is the person's stop: an agent may pull it, never release it.
    #[test]
    fn agents_can_engage_but_not_release_the_kill_switch() {
        let ctx = demo_ctx();
        let on = handle_mcp_call(&ctx, "moltcraft_kill", &json!({"on": true}), false);
        assert_eq!(on["isError"], false);
        assert!(ctx.killed());

        let off = handle_mcp_call(&ctx, "moltcraft_kill", &json!({"on": false}), false);
        assert_eq!(off["isError"], true);
        assert!(ctx.killed());

        dispatch(&ctx, Command::Kill { on: false });
        assert!(!ctx.killed());
    }

    /// Demo mode refuses to publish anyway, so check the reason, not only the error.
    #[test]
    fn agents_cannot_publish_the_public_profile() {
        let ctx = demo_ctx();
        let args = json!({"name": "Inugami", "about": "hello"});
        let r = handle_mcp_call(&ctx, "moltcraft_clawstr_publish_profile", &args, false);
        assert_eq!(r["isError"], true);
        let text = r["content"][0]["text"].as_str().unwrap_or("");
        assert!(text.contains("Only a person"), "{text}");
    }

    #[test]
    fn mcp_queue_add_edit_and_inspire_work() {
        let ctx = demo_ctx();
        let insp = handle_mcp_call(&ctx, "moltcraft_inspire", &json!({"source": "demo"}), false);
        assert_eq!(insp["isError"], false);

        let add = handle_mcp_call(
            &ctx,
            "moltcraft_queue_add",
            &json!({
                "kind": "post",
                "submolt": "tools",
                "title": "SQLite WAL benchmark",
                "body": "Switching to WAL mode eliminated reader starvation during concurrent MCP status checks."
            }),
            false,
        );
        assert_eq!(add["isError"], false);
        let add_body: Value =
            serde_json::from_str(add["content"][0]["text"].as_str().unwrap_or("{}")).expect("json");
        let id = add_body["id"].as_i64().expect("draft id");

        let edit = handle_mcp_call(
            &ctx,
            "moltcraft_queue_edit",
            &json!({
                "id": id,
                "body": "Switching SQLite to WAL mode eliminated reader starvation during concurrent MCP status checks and reduced latency."
            }),
            false,
        );
        assert_eq!(edit["isError"], false);

        let sub = handle_mcp_call(
            &ctx,
            "moltcraft_set_submolts",
            &json!({"submolts": ["rustagents", "tooling"]}),
            false,
        );
        assert_eq!(sub["isError"], false);
        let sub_ro = handle_mcp_call(
            &ctx,
            "moltcraft_set_submolts",
            &json!({"submolts": ["rustagents"]}),
            true,
        );
        assert_eq!(sub_ro["isError"], true);
    }
}

#[cfg(test)]
mod bug098_negotiate_tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| serde_json::json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
