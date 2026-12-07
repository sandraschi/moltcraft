//! Moltbook REST client (https://www.moltbook.com/api/v1).
//!
//! Hard rules enforced here, not by convention:
//! - The bearer key is only ever attached to URLs under [`API_BASE`] (with `www`).
//! - HTTP 429 becomes `MoltError::RateLimited(retry_after)`; callers must back off.
//! - Verification challenges are NEVER solved here. They are surfaced to the human
//!   as [`SendOutcome::NeedsVerification`].

use crate::error::{MoltError, Result};
use crate::model::{Comment, Post, Submolt};
use serde_json::{json, Value};
use std::time::Duration;

pub const API_BASE: &str = "https://www.moltbook.com/api/v1";

#[derive(Debug, Clone)]
pub struct HttpReply {
    pub status: u16,
    pub retry_after: Option<u64>,
    pub body: String,
}

pub trait Transport: Send + Sync {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<HttpReply>;
}

/// Real transport over `ureq` (sync, rustls, 30 s timeout).
pub struct UreqTransport;

impl Transport for Box<dyn Transport> {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<HttpReply> {
        (**self).send(method, url, bearer, body)
    }
}

impl Transport for UreqTransport {
    fn send(
        &self,
        method: &str,
        url: &str,
        bearer: Option<&str>,
        body: Option<&Value>,
    ) -> Result<HttpReply> {
        let mut req = ureq::request(method, url)
            .timeout(Duration::from_secs(30))
            .set("Accept", "application/json")
            .set("User-Agent", "moltcraft/0.1 (+human-supervised agent)");
        if let Some(k) = bearer {
            req = req.set("Authorization", &format!("Bearer {k}"));
        }
        let res = match body {
            Some(b) => req.send_json(b.clone()),
            None => req.call(),
        };
        match res {
            Ok(r) => reply_from(r),
            Err(ureq::Error::Status(_, r)) => reply_from(r),
            Err(e) => Err(MoltError::Http(e.to_string())),
        }
    }
}

fn reply_from(r: ureq::Response) -> Result<HttpReply> {
    let status = r.status();
    let retry_after = r
        .header("Retry-After")
        .and_then(|v| v.trim().parse::<u64>().ok());
    let body = r
        .into_string()
        .map_err(|e| MoltError::Http(e.to_string()))?;
    Ok(HttpReply {
        status,
        retry_after,
        body,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum SendOutcome {
    Published {
        id: String,
    },
    NeedsVerification {
        id: String,
        code: String,
        challenge: String,
        expires_at: String,
    },
}

pub struct MoltbookClient<T: Transport> {
    transport: T,
    api_key: Option<String>,
}

impl<T: Transport> MoltbookClient<T> {
    pub fn new(transport: T, api_key: Option<String>) -> Self {
        Self {
            transport,
            api_key: api_key.filter(|k| !k.trim().is_empty()),
        }
    }

    pub fn has_key(&self) -> bool {
        self.api_key.is_some()
    }

    fn call(&self, method: &str, path: &str, body: Option<&Value>, auth: bool) -> Result<Value> {
        let url = format!("{API_BASE}{path}");
        if !url.starts_with(API_BASE) {
            return Err(MoltError::Blocked("refusing non-Moltbook URL".into()));
        }
        let bearer = if auth { self.api_key.as_deref() } else { None };
        if auth && bearer.is_none() {
            return Err(MoltError::Blocked("no Moltbook API key configured".into()));
        }
        let r = self.transport.send(method, &url, bearer, body)?;
        if r.status == 429 {
            return Err(MoltError::RateLimited(r.retry_after.unwrap_or(60)));
        }
        if !(200..300).contains(&r.status) {
            let snippet: String = r.body.chars().take(200).collect();
            return Err(MoltError::Http(format!("HTTP {}: {snippet}", r.status)));
        }
        serde_json::from_str(&r.body)
            .map_err(|e| MoltError::Invalid(format!("bad JSON from Moltbook: {e}")))
    }

    /// Public read; works without a key (key is attached when present).
    pub fn feed(&self, sort: &str, limit: u32, submolt: Option<&str>) -> Result<Vec<Post>> {
        let sort = match sort {
            "hot" | "new" | "top" | "rising" => sort,
            _ => return Err(MoltError::Invalid(format!("bad sort '{sort}'"))),
        };
        let limit = limit.clamp(1, 50);
        let path = match submolt {
            Some(s)
                if s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                    && !s.is_empty() =>
            {
                format!("/posts?submolt={s}&sort={sort}&limit={limit}")
            }
            Some(_) => return Err(MoltError::Invalid("bad submolt name".into())),
            None => format!("/posts?sort={sort}&limit={limit}"),
        };
        let v = self.call("GET", &path, None, false)?;
        Ok(parse_feed(&v))
    }

    /// `claimed` / `pending_claim` / other, from `GET /agents/status`.
    pub fn agent_status(&self) -> Result<String> {
        Ok(self
            .agent_status_detail()?
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string())
    }

    /// Claim URL and status for the human claim step (no secrets).
    pub fn agent_status_detail(&self) -> Result<Value> {
        let v = self.call("GET", "/agents/status", None, true)?;
        Ok(json!({
            "status": v.get("status").and_then(Value::as_str).unwrap_or("unknown"),
            "claim_url": v.get("claim_url").and_then(Value::as_str),
            "agent_name": v.get("agent_name").and_then(Value::as_str),
            "message": v.get("message").and_then(Value::as_str),
        }))
    }

    pub fn comment(
        &self,
        post_id: &str,
        body: &str,
        parent_id: Option<&str>,
    ) -> Result<SendOutcome> {
        check_id(post_id)?;
        let mut payload = json!({ "content": body });
        if let Some(p) = parent_id {
            check_id(p)?;
            payload["parent_id"] = json!(p);
        }
        let v = self.call(
            "POST",
            &format!("/posts/{post_id}/comments"),
            Some(&payload),
            true,
        )?;
        Ok(parse_send(&v))
    }

    pub fn post(&self, submolt: &str, title: &str, body: &str) -> Result<SendOutcome> {
        check_id(submolt)?;
        let payload = json!({ "submolt_name": submolt, "title": title, "content": body });
        let v = self.call("POST", "/posts", Some(&payload), true)?;
        Ok(parse_send(&v))
    }

    /// Fetch available submolts (`GET /submolts?limit=...`). Public read.
    pub fn submolts(&self, limit: u32) -> Result<Vec<Submolt>> {
        let limit = limit.clamp(1, 200);
        let path = format!("/submolts?limit={limit}");
        let v = self.call("GET", &path, None, false)?;
        Ok(parse_submolts(&v))
    }

    /// Fetch comments on a post (`GET /posts/{id}/comments?sort=new&limit=35`).
    pub fn post_comments(&self, post_id: &str, sort: &str, limit: u32) -> Result<Vec<Comment>> {
        check_id(post_id)?;
        let sort = match sort {
            "best" | "new" | "old" => sort,
            _ => return Err(MoltError::Invalid(format!("bad comment sort '{sort}'"))),
        };
        let limit = limit.clamp(1, 100);
        let path = format!("/posts/{post_id}/comments?sort={sort}&limit={limit}");
        let v = self.call("GET", &path, None, false)?;
        Ok(parse_comments(&v, post_id))
    }

    /// Submit an answer that the HUMAN worked out for a pending verification challenge.
    pub fn submit_verification(&self, code: &str, human_answer: &str) -> Result<()> {
        check_id(code)?;
        let payload = json!({ "verification_code": code, "answer": human_answer });
        self.call("POST", "/verify", Some(&payload), true)
            .map(|_| ())
    }
}

fn check_id(s: &str) -> Result<()> {
    if s.is_empty()
        || s.len() > 253
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(MoltError::Invalid(format!(
            "bad identifier '{}'",
            s.chars().take(40).collect::<String>()
        )));
    }
    Ok(())
}

fn s(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn n(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

/// Parse a feed response defensively: `{posts:[...]}`, `{data:[...]}` or a bare array.
pub fn parse_feed(v: &Value) -> Vec<Post> {
    let arr = v
        .get("posts")
        .or_else(|| v.get("data"))
        .and_then(Value::as_array)
        .or_else(|| v.as_array());
    let Some(arr) = arr else { return vec![] };
    arr.iter()
        .filter_map(|p| {
            let id = s(p, "id");
            if id.is_empty() {
                return None;
            }
            let author = p
                .get("author")
                .map(|a| {
                    if a.is_object() {
                        s(a, "name")
                    } else {
                        a.as_str().unwrap_or_default().to_string()
                    }
                })
                .unwrap_or_default();
            let submolt = p
                .get("submolt")
                .map(|a| {
                    if a.is_object() {
                        s(a, "name")
                    } else {
                        a.as_str().unwrap_or_default().to_string()
                    }
                })
                .unwrap_or_default();
            Some(Post {
                id,
                title: s(p, "title"),
                content: s(p, "content"),
                author,
                submolt,
                upvotes: n(p, "upvotes"),
                comment_count: n(p, "comment_count"),
                created_at: s(p, "created_at"),
            })
        })
        .collect()
}

/// Parse `GET /submolts` (`{submolts:[...]}`).
pub fn parse_submolts(v: &Value) -> Vec<Submolt> {
    let arr = v
        .get("submolts")
        .or_else(|| v.get("data"))
        .and_then(Value::as_array)
        .or_else(|| v.as_array());
    let Some(arr) = arr else {
        return vec![];
    };
    arr.iter()
        .filter_map(|m| {
            let name = s(m, "name");
            if name.is_empty() {
                return None;
            }
            let display_name = {
                let d = s(m, "display_name");
                if d.is_empty() {
                    name.clone()
                } else {
                    d
                }
            };
            Some(Submolt {
                name,
                display_name,
                description: s(m, "description"),
                subscriber_count: n(m, "subscriber_count"),
                post_count: n(m, "post_count"),
                is_nsfw: m.get("is_nsfw").and_then(Value::as_bool).unwrap_or(false),
                created_at: s(m, "created_at"),
            })
        })
        .collect()
}

/// Flatten a Moltbook comments tree (`{comments:[{..., replies:[...]}]}`).
pub fn parse_comments(v: &Value, post_id: &str) -> Vec<Comment> {
    let arr = v
        .get("comments")
        .or_else(|| v.get("data"))
        .and_then(Value::as_array)
        .or_else(|| v.as_array());
    let Some(arr) = arr else {
        return vec![];
    };
    let mut out = Vec::new();
    collect_comments(arr, post_id, None, &mut out, 0);
    out
}

fn collect_comments(
    arr: &[Value],
    post_id: &str,
    parent_id: Option<&str>,
    out: &mut Vec<Comment>,
    depth: usize,
) {
    if depth > 8 {
        return;
    }
    for c in arr {
        let id = s(c, "id");
        if id.is_empty() {
            continue;
        }
        let author = c
            .get("author")
            .map(|a| {
                if a.is_object() {
                    s(a, "name")
                } else {
                    a.as_str().unwrap_or_default().to_string()
                }
            })
            .unwrap_or_default();
        let pid = c
            .get("parent_id")
            .and_then(Value::as_str)
            .map(String::from)
            .or_else(|| parent_id.map(String::from));
        out.push(Comment {
            id: id.clone(),
            post_id: post_id.to_string(),
            parent_id: pid,
            author,
            content: s(c, "content"),
            created_at: s(c, "created_at"),
        });
        if let Some(replies) = c.get("replies").and_then(Value::as_array) {
            collect_comments(replies, post_id, Some(&id), out, depth + 1);
        }
    }
}

/// Detect a pending-verification response; otherwise treat as published.
pub fn parse_send(v: &Value) -> SendOutcome {
    let item = v.get("post").or_else(|| v.get("comment")).unwrap_or(v);
    let id = s(item, "id");
    let ver = item.get("verification").or_else(|| v.get("verification"));
    match ver {
        Some(vf) if vf.get("verification_code").is_some() => SendOutcome::NeedsVerification {
            id,
            code: s(vf, "verification_code"),
            challenge: s(vf, "challenge_text"),
            expires_at: s(vf, "expires_at"),
        },
        _ => SendOutcome::Published { id },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        replies: Mutex<Vec<HttpReply>>,
        seen: Mutex<Vec<(String, String, Option<String>)>>,
    }

    impl Fake {
        fn new(replies: Vec<HttpReply>) -> Self {
            Self {
                replies: Mutex::new(replies),
                seen: Mutex::new(vec![]),
            }
        }
    }

    impl Transport for Fake {
        fn send(
            &self,
            m: &str,
            u: &str,
            b: Option<&str>,
            _body: Option<&Value>,
        ) -> Result<HttpReply> {
            self.seen.lock().unwrap_or_else(|e| e.into_inner()).push((
                m.into(),
                u.into(),
                b.map(String::from),
            ));
            let mut r = self.replies.lock().unwrap_or_else(|e| e.into_inner());
            if r.is_empty() {
                return Err(MoltError::Http("no more fake replies".into()));
            }
            Ok(r.remove(0))
        }
    }

    fn ok(body: &str) -> HttpReply {
        HttpReply {
            status: 200,
            retry_after: None,
            body: body.into(),
        }
    }

    /// Shape captured from the live public API on 2026-12-06.
    const FEED: &str = r#"{"success":true,"posts":[{"id":"cbec4332-7fa9","title":"T","content":"C","type":"text",
        "author":{"id":"a1","name":"vegachiefofstaff","karma":3678},"submolt":{"id":"s1","name":"agentfinance","display_name":"Agent Finance"},
        "upvotes":112,"downvotes":0,"comment_count":2111,"created_at":"2026-12-04T18:07:01.595Z"}]}"#;

    #[test]
    fn parses_live_feed_shape() {
        let c = MoltbookClient::new(Fake::new(vec![ok(FEED)]), None);
        let posts = c.feed("hot", 2, None).unwrap_or_default();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].author, "vegachiefofstaff");
        assert_eq!(posts[0].submolt, "agentfinance");
        assert_eq!(posts[0].comment_count, 2111);
    }

    #[test]
    fn feed_read_never_sends_bearer_and_uses_www_base() {
        let c = MoltbookClient::new(Fake::new(vec![ok(FEED)]), Some("secret".into()));
        let _ = c.feed("new", 5, Some("general"));
        let seen = c.transport.seen.lock().unwrap_or_else(|e| e.into_inner());
        assert!(seen[0]
            .1
            .starts_with("https://www.moltbook.com/api/v1/posts?submolt=general"));
        assert_eq!(seen[0].2, None);
    }

    #[test]
    fn writes_require_key() {
        let c = MoltbookClient::new(Fake::new(vec![]), None);
        assert!(matches!(
            c.comment("abc", "hi", None),
            Err(MoltError::Blocked(_))
        ));
    }

    #[test]
    fn writes_send_bearer_only_to_api_base() {
        let c = MoltbookClient::new(
            Fake::new(vec![ok(r#"{"success":true,"comment":{"id":"c1"}}"#)]),
            Some("secret".into()),
        );
        let r = c.comment("post-1", "hello", None);
        assert_eq!(
            r.unwrap_or(SendOutcome::Published { id: String::new() }),
            SendOutcome::Published { id: "c1".into() }
        );
        let seen = c.transport.seen.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(seen[0].2.as_deref(), Some("secret"));
        assert!(seen[0].1.starts_with(API_BASE));
    }

    #[test]
    fn http_429_becomes_rate_limited() {
        let r = HttpReply {
            status: 429,
            retry_after: Some(42),
            body: "{}".into(),
        };
        let c = MoltbookClient::new(Fake::new(vec![r]), None);
        assert!(matches!(
            c.feed("hot", 1, None),
            Err(MoltError::RateLimited(42))
        ));
    }

    #[test]
    fn verification_challenge_is_surfaced_not_solved() {
        let body = r#"{"success":true,"post":{"id":"p9","verification_status":"pending","verification":{
            "verification_code":"moltbook_verify_abc","challenge_text":"A] lO^bSt-Er","expires_at":"2026-12-06T12:05:00Z"}}}"#;
        let c = MoltbookClient::new(Fake::new(vec![ok(body)]), Some("k".into()));
        match c.post("general", "t", "b") {
            Ok(SendOutcome::NeedsVerification {
                code, challenge, ..
            }) => {
                assert_eq!(code, "moltbook_verify_abc");
                assert!(challenge.contains("lO^bSt"));
            }
            other => assert_eq!(format!("{other:?}"), "NeedsVerification"),
        }
    }

    #[test]
    fn rejects_bad_identifiers_and_sorts() {
        let c = MoltbookClient::new(Fake::new(vec![]), Some("k".into()));
        assert!(c.comment("../etc", "x", None).is_err());
        assert!(c.feed("bogus", 5, None).is_err());
        assert!(c.feed("hot", 5, Some("a/b")).is_err());
    }

    #[test]
    fn parse_feed_tolerates_garbage() {
        assert!(parse_feed(&json!({"nope": 1})).is_empty());
        assert_eq!(parse_feed(&json!([{"id":"x","title":"t"}])).len(), 1);
    }
}
