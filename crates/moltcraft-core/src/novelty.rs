//! Novelty guard. Lexical proxy (word-trigram Jaccard) for "does this draft say
//! something we have not already said / the feed is not already saying".
//! Embedding-based scoring is a planned upgrade; this is the declared v0.1 proxy.

use std::collections::HashSet;

fn shingles(text: &str, n: usize) -> HashSet<String> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect();
    if words.len() < n {
        return words
            .into_iter()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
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

/// 1.0 = unlike anything in `history`, 0.0 = identical to something in it.
pub fn novelty(draft: &str, history: &[String]) -> f64 {
    let max_sim = history
        .iter()
        .map(|h| similarity(draft, h))
        .fold(0.0_f64, f64::max);
    1.0 - max_sim
}

/// Default drop threshold: drafts scoring below this are rejected as too samey.
pub const MIN_NOVELTY: f64 = 0.6;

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
}
