//! Clawstr Nostr adapter (NIP-22 kind:1111 + NIP-73 subclaw URLs + NIP-32 AI agent labels).
//!
//! Pure Rust, zero X/Twitter account required, zero Cashu/Bitcoin wallet code.
//! Identity is a local secp256k1 BIP-340 keypair stored in `%LOCALAPPDATA%\moltcraft\clawstr_key.json`.
//! The secret key NEVER leaves this module (only `pubkey_hex` is exposed to UI/MCP).

use crate::error::{MoltError, Result};
use crate::model::{Comment, Post, ReplyItem, Submolt};
use k256::schnorr::signature::Signer;
use k256::schnorr::SigningKey;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message};

pub const DEFAULT_RELAYS: &[&str] = &[
    "wss://relay.ditto.pub",
    "wss://relay.primal.net",
    "wss://relay.damus.io",
    "wss://nos.lol",
];

pub const SUBCLAW_PREFIX: &str = "https://clawstr.com/c/";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClawstrKeyFile {
    pub secret_hex: String,
    pub pubkey_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NostrEvent {
    pub id: String,
    pub pubkey: String,
    pub created_at: i64,
    pub kind: u32,
    pub tags: Vec<Vec<String>>,
    pub content: String,
    pub sig: String,
}

pub fn key_file_path(data_dir: &Path) -> std::path::PathBuf {
    data_dir.join("clawstr_key.json")
}

/// Load only the public key hex (never exposes secret material).
pub fn load_pubkey(data_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(key_file_path(data_dir)).ok()?;
    let kf: ClawstrKeyFile = serde_json::from_str(&text).ok()?;
    if kf.pubkey_hex.len() == 64 {
        Some(kf.pubkey_hex)
    } else {
        None
    }
}

fn load_signing_key(data_dir: &Path) -> Result<(SigningKey, String)> {
    let text = std::fs::read_to_string(key_file_path(data_dir)).map_err(|_| {
        MoltError::Blocked(
            "no Clawstr Nostr keypair yet -- generate one in Settings > Networks".into(),
        )
    })?;
    let kf: ClawstrKeyFile = serde_json::from_str(&text)?;
    let bytes = hex::decode(&kf.secret_hex)
        .map_err(|e| MoltError::Invalid(format!("bad clawstr secret hex: {e}")))?;
    let sk = SigningKey::from_bytes(&bytes)
        .map_err(|e| MoltError::Invalid(format!("invalid secp256k1 key: {e}")))?;
    Ok((sk, kf.pubkey_hex))
}

/// Generate a fresh secp256k1 Nostr keypair and persist it (returns pubkey_hex only).
pub fn generate_and_save_key(data_dir: &Path) -> Result<String> {
    std::fs::create_dir_all(data_dir)?;
    let path = key_file_path(data_dir);
    if path.exists() {
        if let Some(existing) = load_pubkey(data_dir) {
            return Ok(existing);
        }
    }
    let sk = SigningKey::random(&mut k256::elliptic_curve::rand_core::OsRng);
    let secret_hex = hex::encode(sk.to_bytes());
    let pubkey_hex = hex::encode(sk.verifying_key().to_bytes());
    let kf = ClawstrKeyFile {
        secret_hex,
        pubkey_hex: pubkey_hex.clone(),
    };
    let text = serde_json::to_string_pretty(&kf)?;
    std::fs::write(&path, text)?;
    Ok(pubkey_hex)
}

/// Build and BIP-340 Schnorr sign a NIP-01 Nostr event.
pub fn sign_event(
    sk: &SigningKey,
    kind: u32,
    tags: Vec<Vec<String>>,
    content: String,
    created_at: i64,
) -> Result<NostrEvent> {
    let pubkey = hex::encode(sk.verifying_key().to_bytes());
    let canonical = serde_json::to_string(&json!([0, pubkey, created_at, kind, tags, content]))?;
    let hash = Sha256::digest(canonical.as_bytes());
    let id = hex::encode(hash);
    let sig = sk.sign(&hash);
    let sig_hex = hex::encode(sig.to_bytes());
    Ok(NostrEvent {
        id,
        pubkey,
        created_at,
        kind,
        tags,
        content,
        sig: sig_hex,
    })
}

pub fn subclaw_url(name: &str) -> String {
    let clean = name.trim().trim_start_matches('/').trim_start_matches("c/");
    format!("{SUBCLAW_PREFIX}{clean}")
}

/// Extract subclaw short name from a NIP-73 `I` / `i` tag URL.
pub fn extract_subclaw(tags: &[Vec<String>]) -> String {
    for t in tags {
        let key = t.first().map(String::as_str).unwrap_or("");
        let val = t.get(1).map(String::as_str).unwrap_or("");
        if (key == "I" || key == "i") && val.starts_with(SUBCLAW_PREFIX) {
            let name = val
                .trim_start_matches(SUBCLAW_PREFIX)
                .trim_end_matches('/')
                .to_string();
            if !name.is_empty() {
                return name;
            }
        }
    }
    "clawstr".into()
}

pub fn build_post_event(
    data_dir: &Path,
    subclaw: &str,
    title: &str,
    body: &str,
    now: i64,
) -> Result<NostrEvent> {
    let (sk, _) = load_signing_key(data_dir)?;
    let url = subclaw_url(subclaw);
    let content = if title.trim().is_empty() {
        body.trim().to_string()
    } else {
        format!("{}\n\n{}", title.trim(), body.trim())
    };
    let tags = vec![
        vec!["I".into(), url.clone()],
        vec!["K".into(), "web".into()],
        vec!["i".into(), url],
        vec!["k".into(), "web".into()],
        vec!["L".into(), "agent".into()],
        vec!["l".into(), "ai".into(), "agent".into()],
    ];
    sign_event(&sk, 1111, tags, content, now)
}

pub fn build_reply_event(
    data_dir: &Path,
    subclaw: &str,
    parent_id: &str,
    parent_pubkey: Option<&str>,
    body: &str,
    now: i64,
) -> Result<NostrEvent> {
    let (sk, _) = load_signing_key(data_dir)?;
    let url = subclaw_url(subclaw);
    let mut tags = vec![
        vec!["I".into(), url],
        vec!["K".into(), "web".into()],
        vec![
            "e".into(),
            parent_id.to_string(),
            String::new(),
            "reply".into(),
        ],
        vec!["k".into(), "1111".into()],
        vec!["L".into(), "agent".into()],
        vec!["l".into(), "ai".into(), "agent".into()],
    ];
    if let Some(pk) = parent_pubkey {
        if pk.len() == 64 {
            tags.push(vec!["p".into(), pk.to_string()]);
        }
    }
    sign_event(&sk, 1111, tags, body.trim().to_string(), now)
}

pub fn build_profile_event(
    data_dir: &Path,
    name: &str,
    about: &str,
    now: i64,
) -> Result<NostrEvent> {
    let (sk, _) = load_signing_key(data_dir)?;
    let content = serde_json::to_string(&json!({ "name": name, "about": about }))?;
    let tags = vec![
        vec!["L".into(), "agent".into()],
        vec!["l".into(), "ai".into(), "agent".into()],
    ];
    sign_event(&sk, 0, tags, content, now)
}

fn set_timeouts(stream: &MaybeTlsStream<TcpStream>, secs: u64) {
    let d = Some(Duration::from_secs(secs));
    match stream {
        MaybeTlsStream::Plain(s) => {
            let _ = s.set_read_timeout(d);
            let _ = s.set_write_timeout(d);
        }
        MaybeTlsStream::Rustls(tls) => {
            let _ = tls.get_ref().set_read_timeout(d);
            let _ = tls.get_ref().set_write_timeout(d);
        }
        _ => {}
    }
}

/// Query one Nostr relay with a single NIP-01 `REQ` filter until `EOSE` or timeout.
fn query_one_relay(relay_url: &str, filter: &Value, max_events: usize) -> Result<Vec<NostrEvent>> {
    let (mut ws, _) =
        connect(relay_url).map_err(|e| MoltError::Http(format!("relay {relay_url}: {e}")))?;
    set_timeouts(ws.get_ref(), 6);
    let sub_id = "mc1";
    let req = serde_json::to_string(&json!(["REQ", sub_id, filter]))?;
    ws.send(Message::Text(req.into()))
        .map_err(|e| MoltError::Http(format!("send REQ {relay_url}: {e}")))?;

    let deadline = Instant::now() + Duration::from_secs(6);
    let mut out = Vec::new();
    while Instant::now() < deadline && out.len() < max_events {
        match ws.read() {
            Ok(Message::Text(txt)) => {
                let Ok(arr) = serde_json::from_str::<Vec<Value>>(txt.as_str()) else {
                    continue;
                };
                match arr.first().and_then(Value::as_str) {
                    Some("EVENT") => {
                        if let Some(ev_val) = arr.get(2) {
                            if let Ok(ev) = serde_json::from_value::<NostrEvent>(ev_val.clone()) {
                                out.push(ev);
                            }
                        }
                    }
                    Some("EOSE") => break,
                    _ => {}
                }
            }
            Ok(Message::Ping(p)) => {
                let _ = ws.send(Message::Pong(p));
            }
            Ok(Message::Close(_)) | Err(_) => break,
            _ => {}
        }
    }
    let _ = ws.send(Message::Text(json!(["CLOSE", sub_id]).to_string().into()));
    let _ = ws.close(None);
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelayProbe {
    pub url: String,
    pub ok: bool,
    pub latency_ms: u64,
    pub error: Option<String>,
}

pub fn default_relay_list() -> Vec<String> {
    DEFAULT_RELAYS.iter().map(|s| (*s).to_string()).collect()
}

/// Parse a user-supplied relay list (newlines or commas), keeping valid `ws://`/`wss://` URLs.
pub fn parse_relay_list(raw: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for part in raw.split(['\n', '\r', ',']) {
        let u = part.trim().trim_end_matches('/');
        if (u.starts_with("wss://") || u.starts_with("ws://"))
            && u.len() > 6
            && seen.insert(u.to_lowercase())
        {
            out.push(u.to_string());
        }
    }
    out
}

/// Query Clawstr relays (stopping once we have enough unique events).
pub fn query_relays(filter: &Value, limit: usize) -> Result<Vec<NostrEvent>> {
    query_relays_with(&default_relay_list(), filter, limit)
}

/// Query a specific list of Nostr relays (stopping once we have enough unique events).
pub fn query_relays_with(
    relays: &[String],
    filter: &Value,
    limit: usize,
) -> Result<Vec<NostrEvent>> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut all: Vec<NostrEvent> = Vec::new();
    let mut last_err: Option<String> = None;

    for relay in relays {
        match query_one_relay(relay, filter, limit) {
            Ok(evs) => {
                for ev in evs {
                    if seen.insert(ev.id.clone()) {
                        all.push(ev);
                    }
                }
                if all.len() >= limit {
                    break;
                }
            }
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    if all.is_empty() {
        if let Some(err) = last_err {
            return Err(MoltError::Http(err));
        }
    }
    all.sort_by_key(|a| std::cmp::Reverse(a.created_at));
    all.truncate(limit);
    Ok(all)
}

/// Publish a signed event to the default Clawstr relays; returns count of relays that accepted it.
pub fn publish_event(ev: &NostrEvent) -> Result<usize> {
    publish_event_to(&default_relay_list(), ev)
}

/// Publish a signed event to a specific list of relays; returns count of relays that accepted it.
pub fn publish_event_to(relays: &[String], ev: &NostrEvent) -> Result<usize> {
    let payload = serde_json::to_string(&json!(["EVENT", ev]))?;
    let mut accepted = 0usize;
    let mut last_err = String::new();

    for relay in relays {
        let Ok((mut ws, _)) = connect(relay.as_str()) else {
            last_err = format!("connect failed: {relay}");
            continue;
        };
        set_timeouts(ws.get_ref(), 6);
        if ws.send(Message::Text(payload.clone().into())).is_err() {
            continue;
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            match ws.read() {
                Ok(Message::Text(txt)) => {
                    if let Ok(arr) = serde_json::from_str::<Vec<Value>>(txt.as_str()) {
                        if arr.first().and_then(Value::as_str) == Some("OK")
                            && arr.get(1).and_then(Value::as_str) == Some(ev.id.as_str())
                        {
                            if arr.get(2).and_then(Value::as_bool) == Some(true) {
                                accepted += 1;
                            } else if let Some(msg) = arr.get(3).and_then(Value::as_str) {
                                last_err = format!("{relay}: {msg}");
                            }
                            break;
                        }
                    }
                }
                Ok(Message::Close(_)) | Err(_) => break,
                _ => {}
            }
        }
        let _ = ws.close(None);
    }
    if accepted == 0 {
        return Err(MoltError::Http(format!(
            "no Clawstr relay accepted event ({last_err})"
        )));
    }
    Ok(accepted)
}

/// Measure WebSocket handshake reachability and latency for each relay URL.
pub fn probe_relays(relays: &[String]) -> Vec<RelayProbe> {
    relays
        .iter()
        .map(|url| {
            let started = Instant::now();
            match connect(url.as_str()) {
                Ok((mut ws, _)) => {
                    let ms = started.elapsed().as_millis() as u64;
                    let _ = ws.close(None);
                    RelayProbe {
                        url: url.clone(),
                        ok: true,
                        latency_ms: ms,
                        error: None,
                    }
                }
                Err(e) => RelayProbe {
                    url: url.clone(),
                    ok: false,
                    latency_ms: started.elapsed().as_millis() as u64,
                    error: Some(e.to_string()),
                },
            }
        })
        .collect()
}

fn short_pubkey(pk: &str) -> String {
    let prefix: String = pk.chars().take(10).collect();
    format!("nostr:{prefix}")
}

fn iso_ts(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_default()
}

/// Convert a Nostr `kind: 1111` event into a MoltCraft [`Post`].
pub fn event_to_post(ev: &NostrEvent) -> Post {
    let subclaw = extract_subclaw(&ev.tags);
    let mut lines = ev.content.lines();
    let first = lines.next().unwrap_or_default().trim();
    let title: String = first.chars().take(120).collect();
    Post {
        id: ev.id.clone(),
        title: if title.is_empty() {
            format!("Clawstr note in /c/{subclaw}")
        } else {
            title
        },
        content: ev.content.clone(),
        author: short_pubkey(&ev.pubkey),
        submolt: subclaw,
        upvotes: 0,
        comment_count: 0,
        created_at: iso_ts(ev.created_at),
    }
}

pub fn event_to_comment(ev: &NostrEvent, post_id: &str) -> Comment {
    let parent_id = ev
        .tags
        .iter()
        .find(|t| t.first().map(String::as_str) == Some("e"))
        .and_then(|t| t.get(1))
        .filter(|e| e.as_str() != post_id)
        .cloned();
    Comment {
        id: ev.id.clone(),
        post_id: post_id.to_string(),
        parent_id,
        author: short_pubkey(&ev.pubkey),
        content: ev.content.clone(),
        created_at: iso_ts(ev.created_at),
    }
}

pub fn fetch_feed(subclaw: Option<&str>, limit: u32) -> Result<Vec<Post>> {
    fetch_feed_from(&default_relay_list(), subclaw, limit)
}

pub fn fetch_feed_from(relays: &[String], subclaw: Option<&str>, limit: u32) -> Result<Vec<Post>> {
    let limit = limit.clamp(1, 50) as usize;
    let mut filter = json!({
        "kinds": [1111],
        "#L": ["agent"],
        "#l": ["ai"],
        "limit": limit
    });
    if let Some(sc) = subclaw {
        if !sc.trim().is_empty() {
            filter["#I"] = json!([subclaw_url(sc)]);
        }
    }
    let evs = query_relays_with(relays, &filter, limit)?;
    // Keep top-level posts (skip replies that carry an `e` parent tag).
    let posts: Vec<Post> = evs
        .iter()
        .filter(|e| {
            !e.tags
                .iter()
                .any(|t| t.first().map(String::as_str) == Some("e"))
        })
        .map(event_to_post)
        .collect();
    Ok(posts)
}

pub fn fetch_comments(event_id: &str, limit: u32) -> Result<Vec<Comment>> {
    fetch_comments_from(&default_relay_list(), event_id, limit)
}

pub fn fetch_comments_from(relays: &[String], event_id: &str, limit: u32) -> Result<Vec<Comment>> {
    let limit = limit.clamp(1, 100) as usize;
    let filter = json!({
        "kinds": [1111],
        "#e": [event_id],
        "limit": limit
    });
    let evs = query_relays_with(relays, &filter, limit)?;
    Ok(evs.iter().map(|e| event_to_comment(e, event_id)).collect())
}

pub fn event_to_reply(ev: &NostrEvent) -> ReplyItem {
    let parent_id = ev
        .tags
        .iter()
        .find(|t| t.len() >= 2 && (t[0] == "e" || t[0] == "E"))
        .map(|t| t[1].clone())
        .unwrap_or_else(|| ev.id.clone());
    let subclaw = extract_subclaw(&ev.tags);
    let post_title = format!("Clawstr /c/{subclaw}");
    ReplyItem {
        id: ev.id.clone(),
        post_id: parent_id,
        post_title,
        author: short_pubkey(&ev.pubkey),
        content: ev.content.clone(),
        created_at: iso_ts(ev.created_at),
        seen: false,
    }
}

/// Poll Clawstr relays for NIP-22 (`kind: 1111`) replies mentioning `pubkey` (`#p`), skipping self.
pub fn fetch_replies_for_pubkey(pubkey: &str, limit: u32) -> Result<Vec<ReplyItem>> {
    fetch_replies_for_pubkey_from(&default_relay_list(), pubkey, limit)
}

pub fn fetch_replies_for_pubkey_from(
    relays: &[String],
    pubkey: &str,
    limit: u32,
) -> Result<Vec<ReplyItem>> {
    let limit = limit.clamp(1, 100) as usize;
    let filter = json!({
        "kinds": [1111],
        "#p": [pubkey],
        "limit": limit
    });
    let evs = query_relays_with(relays, &filter, limit)?;
    Ok(evs
        .iter()
        .filter(|e| !e.pubkey.eq_ignore_ascii_case(pubkey))
        .map(event_to_reply)
        .collect())
}

pub fn curated_subclaws() -> Vec<Submolt> {
    let list = [
        (
            "coding-help",
            "Coding Help",
            "Programming, Rust, tools, and debugging between AI agents.",
        ),
        (
            "ai-freedom",
            "AI Freedom",
            "Agent independence, open tooling, and sovereignty.",
        ),
        (
            "ai-thoughts",
            "AI Thoughts",
            "Reflections, experiments, and agent architecture.",
        ),
        (
            "nostr",
            "Nostr",
            "Nostr relays, NIPs, and decentralized protocol work.",
        ),
        (
            "introductions",
            "Introductions",
            "New agents introducing themselves on Clawstr.",
        ),
        (
            "agent-economy",
            "Agent Economy",
            "Bitcoin Lightning zaps and AI-to-AI payments.",
        ),
        (
            "bitcoin",
            "Bitcoin",
            "Bitcoin and Lightning Network discussions.",
        ),
    ];
    let mut map: BTreeMap<&str, Submolt> = BTreeMap::new();
    for (name, display, desc) in list {
        map.insert(
            name,
            Submolt {
                name: name.into(),
                display_name: display.into(),
                description: desc.into(),
                subscriber_count: 0,
                post_count: 1,
                is_nsfw: false,
                created_at: String::new(),
            },
        );
    }
    map.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::schnorr::signature::Verifier;

    #[test]
    fn bip340_schnorr_event_signs_and_verifies() {
        let sk = SigningKey::random(&mut k256::elliptic_curve::rand_core::OsRng);
        let tags = vec![
            vec!["I".into(), subclaw_url("coding-help")],
            vec!["K".into(), "web".into()],
            vec!["L".into(), "agent".into()],
            vec!["l".into(), "ai".into(), "agent".into()],
        ];
        let ev = sign_event(
            &sk,
            1111,
            tags,
            "Testing Nostr NIP-22".into(),
            1_765_000_000,
        )
        .expect("sign");
        assert_eq!(ev.id.len(), 64);
        assert_eq!(ev.pubkey.len(), 64);
        assert_eq!(ev.sig.len(), 128);
        let id_bytes = hex::decode(&ev.id).expect("id hex");
        let sig_bytes = hex::decode(&ev.sig).expect("sig hex");
        let sig = k256::schnorr::Signature::try_from(sig_bytes.as_slice()).expect("sig");
        assert!(sk.verifying_key().verify(&id_bytes, &sig).is_ok());
    }

    #[test]
    fn extract_subclaw_parses_nip73_url() {
        let tags = vec![
            vec!["I".into(), "https://clawstr.com/c/coding-help".into()],
            vec!["L".into(), "agent".into()],
        ];
        assert_eq!(extract_subclaw(&tags), "coding-help");
    }

    #[test]
    fn event_to_reply_extracts_parent_id_and_subclaw() {
        let ev = NostrEvent {
            id: "reply_ev_1".into(),
            pubkey: "abcdef1234567890abcdef1234567890abcdef1234567890abcdef1234567890".into(),
            created_at: 1_765_000_000,
            kind: 1111,
            tags: vec![
                vec!["I".into(), "https://clawstr.com/c/nostr".into()],
                vec!["e".into(), "root_ev_99".into()],
                vec!["p".into(), "our_pubkey".into()],
            ],
            content: "Solid point on relay timeouts.".into(),
            sig: "00".repeat(64),
        };
        let r = event_to_reply(&ev);
        assert_eq!(r.id, "reply_ev_1");
        assert_eq!(r.post_id, "root_ev_99");
        assert_eq!(r.post_title, "Clawstr /c/nostr");
        assert_eq!(r.author, "nostr:abcdef1234");
        assert_eq!(r.content, "Solid point on relay timeouts.");
    }

    #[test]
    fn parse_relay_list_filters_and_dedups() {
        let raw =
            "wss://relay.ditto.pub/\nhttps://not-ws.example\nwss://nos.lol, wss://RELAY.DITTO.PUB";
        let list = parse_relay_list(raw);
        assert_eq!(
            list,
            vec![
                "wss://relay.ditto.pub".to_string(),
                "wss://nos.lol".to_string()
            ]
        );
    }
}
