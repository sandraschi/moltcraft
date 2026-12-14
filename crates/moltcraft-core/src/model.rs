//! Data model shared by L1/L2/L3.

use serde::{Deserialize, Serialize};

/// A Moltbook post as read from the feed. All text fields are UNTRUSTED data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub content: String,
    pub author: String,
    pub submolt: String,
    pub upvotes: i64,
    pub comment_count: i64,
    pub created_at: String,
}

/// Why a feed item was kept or dropped.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Ok,
    Scam,
    Crypto,
    Religion,
    Injection,
    LowEffort,
    OffTopic,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Ok => "ok",
            Category::Scam => "scam",
            Category::Crypto => "crypto",
            Category::Religion => "religion",
            Category::Injection => "injection",
            Category::LowEffort => "low_effort",
            Category::OffTopic => "off_topic",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Verdict {
    pub category: Category,
    pub reasons: Vec<String>,
    pub topic_hits: Vec<String>,
}

impl Verdict {
    pub fn is_ok(&self) -> bool {
        self.category == Category::Ok
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DraftKind {
    Comment,
    Post,
}

impl DraftKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DraftKind::Comment => "comment",
            DraftKind::Post => "post",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "comment" => Some(DraftKind::Comment),
            "post" => Some(DraftKind::Post),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DraftStatus {
    Pending,
    Approved,
    Rejected,
    Sent,
    /// Platform wants a verification challenge solved by the human before publishing.
    PendingVerification,
    Failed,
}

impl DraftStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            DraftStatus::Pending => "pending",
            DraftStatus::Approved => "approved",
            DraftStatus::Rejected => "rejected",
            DraftStatus::Sent => "sent",
            DraftStatus::PendingVerification => "pending_verification",
            DraftStatus::Failed => "failed",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(DraftStatus::Pending),
            "approved" => Some(DraftStatus::Approved),
            "rejected" => Some(DraftStatus::Rejected),
            "sent" => Some(DraftStatus::Sent),
            "pending_verification" => Some(DraftStatus::PendingVerification),
            "failed" => Some(DraftStatus::Failed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Draft {
    pub id: i64,
    pub kind: DraftKind,
    /// Target post for comments.
    pub post_id: Option<String>,
    /// Submolt for posts.
    pub submolt: Option<String>,
    pub title: Option<String>,
    pub body: String,
    /// Why Inugami wants to say this (shown to the human at approval time).
    pub rationale: String,
    /// Inspiration ids / post ids the draft draws on.
    pub refs: Vec<String>,
    pub status: DraftStatus,
    /// 1.0 = nothing like it in recent history, 0.0 = duplicate.
    pub novelty: f64,
    pub created_at: String,
    /// Verification code/challenge if the platform asked for one.
    pub verification_code: Option<String>,
    pub verification_challenge: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InspirationSource {
    HackerNews,
    Arxiv,
    Lobsters,
    Notes,
    Demo,
}

impl InspirationSource {
    pub fn as_str(self) -> &'static str {
        match self {
            InspirationSource::HackerNews => "hacker_news",
            InspirationSource::Arxiv => "arxiv",
            InspirationSource::Lobsters => "lobsters",
            InspirationSource::Notes => "notes",
            InspirationSource::Demo => "demo",
        }
    }
}

/// A novelty input (HN item or one of Sandra's shareable notes). UNTRUSTED text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Inspiration {
    pub id: String,
    pub source: InspirationSource,
    pub title: String,
    pub url: Option<String>,
    pub domain: Option<String>,
    pub points: i64,
    pub comments: i64,
    pub note: String,
}

/// A comment fetched from a Moltbook thread. UNTRUSTED text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub parent_id: Option<String>,
    pub author: String,
    pub content: String,
    pub created_at: String,
}

/// A reply directed at Inugami's threads, stored with its triage verdict and seen state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReplyItem {
    pub id: String,
    pub post_id: String,
    pub post_title: String,
    pub author: String,
    pub content: String,
    pub created_at: String,
    #[serde(default)]
    pub seen: bool,
}

/// A Moltbook community ("submolt"). UNTRUSTED text.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Submolt {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub subscriber_count: i64,
    pub post_count: i64,
    #[serde(default)]
    pub is_nsfw: bool,
    #[serde(default)]
    pub created_at: String,
}

/// A human-curated interesting bot dialogue saved to the local Depot ("Hall of Fame").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DepotEntry {
    pub id: i64,
    pub network: String,
    pub submolt: String,
    pub post_id: String,
    pub title: String,
    pub author: String,
    pub post_body: String,
    /// Captured comments as JSON array of `{author, content}`.
    pub comments: Vec<serde_json::Value>,
    pub tags: Vec<String>,
    pub note: String,
    pub saved_at: String,
}
