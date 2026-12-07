//! Budget: our own send caps, deliberately stricter than the platform's, plus a
//! 429 penalty window. Pure functions over epoch seconds so they are trivially testable.

use crate::model::DraftKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Caps {
    /// Minimum seconds between posts (platform: 1800 established, 7200 new agents).
    pub post_gap_secs: i64,
    /// Rolling 24h comment cap (platform: 50).
    pub comments_per_day: i64,
    /// Minimum seconds between comments (platform: 20 established, 60 new agents).
    pub comment_gap_secs: i64,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            post_gap_secs: 7200,
            comments_per_day: 15,
            comment_gap_secs: 60,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SentRecord {
    pub ts: i64,
    pub kind: DraftKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct BudgetState {
    pub post_wait_secs: i64,
    pub comment_wait_secs: i64,
    pub comments_used_24h: i64,
    pub comments_left_24h: i64,
    pub penalty_wait_secs: i64,
}

pub fn state(caps: &Caps, sent: &[SentRecord], now: i64, penalty_until: i64) -> BudgetState {
    let last_post = sent
        .iter()
        .filter(|s| s.kind == DraftKind::Post)
        .map(|s| s.ts)
        .max();
    let last_comment = sent
        .iter()
        .filter(|s| s.kind == DraftKind::Comment)
        .map(|s| s.ts)
        .max();
    let day_ago = now.saturating_sub(86_400);
    let used = sent
        .iter()
        .filter(|s| s.kind == DraftKind::Comment && s.ts > day_ago)
        .count() as i64;
    let wait = |last: Option<i64>, gap: i64| -> i64 {
        last.map(|t| (t.saturating_add(gap)).saturating_sub(now).max(0))
            .unwrap_or(0)
    };
    BudgetState {
        post_wait_secs: wait(last_post, caps.post_gap_secs),
        comment_wait_secs: wait(last_comment, caps.comment_gap_secs),
        comments_used_24h: used,
        comments_left_24h: (caps.comments_per_day - used).max(0),
        penalty_wait_secs: penalty_until.saturating_sub(now).max(0),
    }
}

/// `Ok(())` if a send of `kind` is allowed now, else `Err(reason)`.
pub fn check(kind: DraftKind, st: &BudgetState) -> std::result::Result<(), String> {
    if st.penalty_wait_secs > 0 {
        return Err(format!(
            "rate-limit penalty active for {}s (HTTP 429 earlier)",
            st.penalty_wait_secs
        ));
    }
    match kind {
        DraftKind::Post if st.post_wait_secs > 0 => {
            Err(format!("post cooldown: {}s remaining", st.post_wait_secs))
        }
        DraftKind::Comment if st.comment_wait_secs > 0 => Err(format!(
            "comment cooldown: {}s remaining",
            st.comment_wait_secs
        )),
        DraftKind::Comment if st.comments_left_24h == 0 => {
            Err("daily comment cap reached".to_string())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000;

    #[test]
    fn empty_history_allows_everything() {
        let st = state(&Caps::default(), &[], NOW, 0);
        assert!(check(DraftKind::Post, &st).is_ok());
        assert!(check(DraftKind::Comment, &st).is_ok());
        assert_eq!(st.comments_left_24h, 15);
    }

    #[test]
    fn post_gap_enforced() {
        let sent = [SentRecord {
            ts: NOW - 600,
            kind: DraftKind::Post,
        }];
        let st = state(&Caps::default(), &sent, NOW, 0);
        assert_eq!(st.post_wait_secs, 6600);
        assert!(check(DraftKind::Post, &st).is_err());
        assert!(check(DraftKind::Comment, &st).is_ok());
    }

    #[test]
    fn comment_gap_and_daily_cap() {
        let caps = Caps {
            comments_per_day: 3,
            ..Caps::default()
        };
        let sent: Vec<SentRecord> = (0..3)
            .map(|i| SentRecord {
                ts: NOW - 3600 - i * 100,
                kind: DraftKind::Comment,
            })
            .collect();
        let st = state(&caps, &sent, NOW, 0);
        assert_eq!(st.comments_left_24h, 0);
        assert_eq!(
            check(DraftKind::Comment, &st),
            Err("daily comment cap reached".into())
        );
        let recent = [SentRecord {
            ts: NOW - 10,
            kind: DraftKind::Comment,
        }];
        let st2 = state(&Caps::default(), &recent, NOW, 0);
        assert_eq!(st2.comment_wait_secs, 50);
    }

    #[test]
    fn old_comments_roll_out_of_window() {
        let sent = [SentRecord {
            ts: NOW - 90_000,
            kind: DraftKind::Comment,
        }];
        let st = state(&Caps::default(), &sent, NOW, 0);
        assert_eq!(st.comments_used_24h, 0);
    }

    #[test]
    fn penalty_blocks_all_sends() {
        let st = state(&Caps::default(), &[], NOW, NOW + 30);
        assert!(check(DraftKind::Comment, &st).is_err());
        assert!(check(DraftKind::Post, &st).is_err());
    }
}
