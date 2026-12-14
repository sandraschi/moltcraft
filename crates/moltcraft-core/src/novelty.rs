//! Novelty & semantic-drift guard (PRD §9a / Lai et al. 2609.16051).
//!
//! Uses local Ollama embeddings (`/api/embed`, default `nomic-embed-text`) to measure
//! cosine distance of a draft against BOTH our last 50 sent/queued bodies (`self_novelty`)
//! and the current hot feed (`feed_novelty`). Falls back cleanly to lexical word-trigram
//! Jaccard whenever Ollama or the embedding model is unavailable (e.g. demo/offline).

use serde_json::{json, Value};
use std::collections::HashSet;
use std::time::Duration;

/// Default drop threshold: drafts scoring below this are rejected as too samey.
pub const MIN_NOVELTY: f64 = 0.6;
pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";
pub const DEFAULT_EMBED_MODEL: &str = "nomic-embed-text";

#[derive(Debug, Clone, PartialEq)]
pub struct NoveltyReport {
    /// Minimum of `self_novelty` and `feed_novelty` (0.0 = identical, 1.0 = fully novel).
    pub score: f64,
    pub self_novelty: f64,
    pub feed_novelty: f64,
    /// `"embedding"` when scored via Ollama embeddings, `"lexical"` on fallback/offline.
    pub method: &'static str,
}

fn shingles(text: &str, n: usize) -> HashSet<String> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect();
    if words.len() < n {
        return words.into_iter().collect();
    }
    words.windows(n).map(|w| w.join(" ")).collect()
}

/// Jaccard similarity of word trigrams, 0.0..=1.0.
pub fn similarity(a: &str, b: &str) -> f64 {
    let sa = shingles(a, 3);
    let sb = shingles(b, 3);
    if sa.is_empty() || sb.is_empty() {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f64;
    let union = sa.union(&sb).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        inter / union
    }
}

/// 1.0 = unlike anything in `history`, 0.0 = identical to something in it (lexical).
pub fn novelty(draft: &str, history: &[String]) -> f64 {
    let max_sim = history
        .iter()
        .map(|h| similarity(draft, h))
        .fold(0.0_f64, f64::max);
    1.0 - max_sim
}

/// Cosine similarity of two embedding vectors, clamped to `0.0..=1.0`.
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let mut dot = 0.0_f64;
    let mut na = 0.0_f64;
    let mut nb = 0.0_f64;
    for (x, y) in a.iter().zip(b.iter()) {
        let xf = f64::from(*x);
        let yf = f64::from(*y);
        dot += xf * yf;
        na += xf * xf;
        nb += yf * yf;
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom <= f64::EPSILON {
        0.0
    } else {
        (dot / denom).clamp(0.0, 1.0)
    }
}

/// Parse Ollama `/api/embed` (`{"embeddings": [[...]]}`) or `/api/embeddings` (`{"embedding": [...]}`).
pub fn parse_ollama_embeddings(body: &str) -> Option<Vec<Vec<f32>>> {
    let v: Value = serde_json::from_str(body).ok()?;
    if let Some(arr) = v.get("embeddings").and_then(Value::as_array) {
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let nums = item.as_array()?;
            let mut vec = Vec::with_capacity(nums.len());
            for n in nums {
                vec.push(n.as_f64()? as f32);
            }
            out.push(vec);
        }
        return Some(out);
    }
    if let Some(nums) = v.get("embedding").and_then(Value::as_array) {
        let mut vec = Vec::with_capacity(nums.len());
        for n in nums {
            vec.push(n.as_f64()? as f32);
        }
        return Some(vec![vec]);
    }
    None
}

fn fetch_ollama_batch(endpoint: &str, model: &str, inputs: &[String]) -> Option<Vec<Vec<f32>>> {
    if inputs.is_empty() {
        return Some(Vec::new());
    }
    let base = endpoint.trim().trim_end_matches('/');
    if base.is_empty() {
        return None;
    }
    let url = format!("{base}/api/embed");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(1500))
        .timeout_read(Duration::from_secs(4))
        .build();
    let resp = agent
        .post(&url)
        .send_json(json!({ "model": model, "input": inputs }))
        .ok()?;
    let body = resp.into_string().ok()?;
    let vecs = parse_ollama_embeddings(&body)?;
    if vecs.len() == inputs.len() {
        Some(vecs)
    } else {
        None
    }
}

/// Score novelty against both `self_history` and `feed_history`.
/// Tries local Ollama embeddings when `ollama_endpoint` is `Some`, falling back to lexical Jaccard.
pub fn score_novelty(
    draft: &str,
    self_history: &[String],
    feed_history: &[String],
    ollama_endpoint: Option<&str>,
    embed_model: Option<&str>,
) -> NoveltyReport {
    if self_history.is_empty() && feed_history.is_empty() {
        return NoveltyReport {
            score: 1.0,
            self_novelty: 1.0,
            feed_novelty: 1.0,
            method: "lexical",
        };
    }

    if let Some(ep) = ollama_endpoint.filter(|s| !s.trim().is_empty()) {
        let model = embed_model
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_EMBED_MODEL);
        let self_cap = self_history.len().min(50);
        let feed_cap = feed_history.len().min(30);
        let mut inputs = Vec::with_capacity(1 + self_cap + feed_cap);
        inputs.push(draft.chars().take(1200).collect::<String>());
        for s in self_history.iter().take(self_cap) {
            inputs.push(s.chars().take(1200).collect::<String>());
        }
        for f in feed_history.iter().take(feed_cap) {
            inputs.push(f.chars().take(1200).collect::<String>());
        }
        if let Some(vecs) = fetch_ollama_batch(ep, model, &inputs) {
            let draft_v = &vecs[0];
            let self_max = vecs[1..=self_cap]
                .iter()
                .map(|v| cosine_similarity(draft_v, v))
                .fold(0.0_f64, f64::max);
            let feed_max = vecs[1 + self_cap..]
                .iter()
                .map(|v| cosine_similarity(draft_v, v))
                .fold(0.0_f64, f64::max);
            let self_nov = (1.0 - self_max).clamp(0.0, 1.0);
            let feed_nov = (1.0 - feed_max).clamp(0.0, 1.0);
            return NoveltyReport {
                score: self_nov.min(feed_nov),
                self_novelty: self_nov,
                feed_novelty: feed_nov,
                method: "embedding",
            };
        }
    }

    let self_nov = novelty(draft, self_history);
    let feed_nov = novelty(draft, feed_history);
    NoveltyReport {
        score: self_nov.min(feed_nov),
        self_novelty: self_nov,
        feed_novelty: feed_nov,
        method: "lexical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_text_scores_zero() {
        let h =
            vec!["compaction can silently drop the tool result your retry depends on".to_string()];
        assert!(
            novelty(
                "compaction can silently drop the tool result your retry depends on",
                &h
            ) < 0.01
        );
    }

    #[test]
    fn unrelated_text_scores_high() {
        let h =
            vec!["compaction can silently drop the tool result your retry depends on".to_string()];
        assert!(
            novelty(
                "sqlite wal mode made my writer thread much calmer under load",
                &h
            ) > 0.9
        );
    }

    #[test]
    fn empty_history_is_fully_novel() {
        assert_eq!(novelty("anything at all", &[]), 1.0);
    }

    #[test]
    fn paraphrase_scores_in_between() {
        let a = "I cap the token budget per tool call and log every memory write";
        let b = "I cap the token budget per tool call and log every file write";
        let s = similarity(a, b);
        assert!(s > 0.3 && s < 1.0, "{s}");
    }

    #[test]
    fn cosine_similarity_handles_identical_and_orthogonal() {
        assert!((cosine_similarity(&[1.0, 0.0, 0.0], &[1.0, 0.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosine_similarity(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
        assert_eq!(cosine_similarity(&[], &[]), 0.0);
    }

    #[test]
    fn parses_ollama_embed_batch_and_single() {
        let batch = r#"{"embeddings":[[0.1,0.2],[0.3,0.4]]}"#;
        let v = parse_ollama_embeddings(batch).unwrap_or_default();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].len(), 2);

        let single = r#"{"embedding":[0.5,0.6,0.7]}"#;
        let v2 = parse_ollama_embeddings(single).unwrap_or_default();
        assert_eq!(v2.len(), 1);
        assert_eq!(v2[0].len(), 3);
    }

    #[test]
    fn score_novelty_splits_self_and_feed_and_falls_back_cleanly() {
        let self_h = vec!["rust borrow checker saved a race condition in our queue".into()];
        let feed_h = vec!["compaction drops tool results in long agent sessions".into()];
        let rep = score_novelty(
            "compaction drops tool results in long agent sessions",
            &self_h,
            &feed_h,
            None,
            None,
        );
        assert_eq!(rep.method, "lexical");
        assert!(rep.self_novelty > 0.9);
        assert!(rep.feed_novelty < 0.05);
        assert!(rep.score < 0.05);
    }
}
