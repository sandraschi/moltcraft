//! Universal command bus. CLI, MCP and the egui app all build a `Command` and call
//! [`dispatch`], so the three surfaces cannot disagree. `dispatch` never panics: errors
//! are encoded as `{"ok": false, "error": "..."}`.

use crate::budget;
use crate::client::{MoltbookClient, SendOutcome};
use crate::ctx::Ctx;
use crate::demo;
use crate::error::{MoltError, Result};
use crate::model::*;
use crate::novelty;
use crate::sources;
use crate::store::NewDraft;
use crate::triage::{self, TriageConfig};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Status,
    Feed {
        #[serde(default = "d_sort")]
        sort: String,
        #[serde(default = "d_limit")]
        limit: u32,
        #[serde(default)]
        submolt: Option<String>,
    },
    SetSubmolts {
        submolts: Vec<String>,
    },
    Posts {
        #[serde(default = "d_limit")]
        limit: u32,
    },
    PostComments {
        post_id: String,
        #[serde(default = "d_comment_sort")]
        sort: String,
        #[serde(default = "d_comment_limit")]
        limit: u32,
    },
    Submolts {
        #[serde(default = "d_submolt_limit")]
        limit: u32,
    },
    Inspire {
        /// `hn`, `notes` or `demo` (demo is implied in demo mode).
        #[serde(default = "d_hn")]
        source: String,
    },
    Inspirations {
        #[serde(default = "d_limit")]
        limit: u32,
    },
    QueueList {
        #[serde(default)]
        status: Option<String>,
    },
    QueueAdd {
        kind: String,
        #[serde(default)]
        post_id: Option<String>,
        #[serde(default)]
        submolt: Option<String>,
        #[serde(default)]
        title: Option<String>,
        body: String,
        #[serde(default)]
        rationale: String,
        #[serde(default)]
        refs: Vec<String>,
    },
    QueueEdit {
        id: i64,
        body: String,
    },
    QueueApprove {
        id: i64,
        /// The text the person read. If the draft says something else by now,
        /// it is not approved.
        #[serde(default)]
        body: Option<String>,
    },
    QueueReject {
        id: i64,
    },
    Send {
        id: i64,
    },
    /// Human-supplied answer to a pending verification challenge. Never computed by moltcraft.
    Verify {
        id: i64,
        answer: String,
    },
    Budget,
    Mute {
        name: String,
    },
    Unmute {
        name: String,
    },
    Kill {
        on: bool,
    },
    SetLive {
        on: bool,
    },
    SetNetwork {
        network: String,
    },
    ClawstrInit,
    ClawstrPublishProfile {
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        about: Option<String>,
    },
    ClawstrRelays,
    SetClawstrRelays {
        relays: Vec<String>,
    },
    ClawstrProbeRelays,
    Skills,
    SkillRead {
        name: String,
    },
    Personas,
    SetPersona {
        name: String,
    },
    DepotSave {
        #[serde(default)]
        network: Option<String>,
        submolt: String,
        post_id: String,
        title: String,
        author: String,
        post_body: String,
        #[serde(default)]
        comments: Vec<Value>,
        #[serde(default)]
        tags: Vec<String>,
        #[serde(default)]
        note: String,
    },
    DepotList {
        #[serde(default)]
        query: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default = "d_limit")]
        limit: u32,
    },
    DepotDelete {
        id: i64,
    },
    CheckReplies,
    Replies {
        #[serde(default)]
        unread_only: bool,
        #[serde(default = "d_limit")]
        limit: u32,
    },
    MarkReplySeen {
        id: String,
    },
    Audit {
        #[serde(default = "d_limit")]
        limit: u32,
    },
    Persona,
    /// Live only: `GET /agents/status` (claim URL for Sandra; moltcraft does not claim).
    AgentStatus,
    Reset,
}

fn d_sort() -> String {
    "hot".into()
}
fn d_comment_sort() -> String {
    "best".into()
}
fn d_limit() -> u32 {
    25
}
fn d_comment_limit() -> u32 {
    35
}
fn d_submolt_limit() -> u32 {
    100
}
fn d_hn() -> String {
    "hn".into()
}

pub fn dispatch(ctx: &Ctx, cmd: Command) -> Value {
    match run(ctx, cmd) {
        Ok(mut v) => {
            if let Some(o) = v.as_object_mut() {
                o.insert("ok".into(), json!(true));
                o.insert(
                    "vendor".into(),
                    json!(if ctx.demo { "demo" } else { "live" }),
                );
            }
            v
        }
        Err(e) => {
            json!({"ok": false, "error": e.to_string(), "vendor": if ctx.demo {"demo"} else {"live"}})
        }
    }
}

fn client(ctx: &Ctx) -> MoltbookClient<&dyn crate::client::Transport> {
    MoltbookClient::new(ctx.transport.as_ref(), ctx.resolved_api_key())
}

impl crate::client::Transport for &dyn crate::client::Transport {
    fn send(
        &self,
        m: &str,
        u: &str,
        b: Option<&str>,
        body: Option<&Value>,
    ) -> Result<crate::client::HttpReply> {
        (**self).send(m, u, b, body)
    }
}

fn triage_cfg(ctx: &Ctx) -> TriageConfig {
    TriageConfig {
        topics: ctx.persona.topics.clone(),
        require_topic: true,
    }
}

fn run(ctx: &Ctx, cmd: Command) -> Result<Value> {
    match cmd {
        Command::Status => status(ctx),
        Command::Feed {
            sort,
            limit,
            submolt,
        } => feed(ctx, &sort, limit, submolt.as_deref()),
        Command::SetSubmolts { submolts } => set_submolts(ctx, &submolts),
        Command::Posts { limit } => {
            let items: Vec<Value> = ctx
                .store
                .posts(limit.clamp(1, 200))?
                .iter()
                .map(|(p, v)| post_json(p, v))
                .collect();
            Ok(json!({"items": items}))
        }
        Command::PostComments {
            post_id,
            sort,
            limit,
        } => post_comments(ctx, &post_id, &sort, limit),
        Command::Submolts { limit } => list_submolts(ctx, limit),
        Command::Inspire { source } => inspire(ctx, &source),
        Command::Inspirations { limit } => {
            Ok(json!({"items": ctx.store.inspirations(limit.clamp(1, 200))?}))
        }
        Command::QueueList { status } => {
            let st = match status.as_deref() {
                None | Some("") | Some("all") => None,
                Some(s) => Some(
                    DraftStatus::parse(s)
                        .ok_or_else(|| MoltError::Invalid(format!("bad status '{s}'")))?,
                ),
            };
            Ok(json!({"items": ctx.store.drafts(st)?}))
        }
        Command::QueueAdd {
            kind,
            post_id,
            submolt,
            title,
            body,
            rationale,
            refs,
        } => queue_add(ctx, &kind, post_id, submolt, title, body, rationale, refs),
        Command::QueueEdit { id, body } => {
            let d = ctx.store.draft(id)?;
            if d.status != DraftStatus::Pending {
                return Err(MoltError::Blocked(
                    "only pending drafts can be edited".into(),
                ));
            }
            let tmp = to_new_draft(&d, body.clone(), 1.0);
            let rep = gate_draft(ctx, &tmp, Some(id))?;
            let _ = rep;
            ctx.store.set_body(id, &body)?;
            ctx.store.audit("draft_edit", &format!("id={id}"))?;
            Ok(json!({"id": id}))
        }
        Command::QueueApprove { id, body } => {
            if ctx.killed() {
                return Err(MoltError::Blocked("kill switch is on".into()));
            }
            let d = ctx.store.draft(id)?;
            if d.status != DraftStatus::Pending {
                return Err(MoltError::Blocked(format!(
                    "draft is {}, not pending",
                    d.status.as_str()
                )));
            }
            let read = body.unwrap_or(d.body);
            if !ctx.store.approve(id, &read)? {
                return Err(MoltError::Blocked(format!(
                    "draft {id} has changed since you read it and was not approved; read it again"
                )));
            }
            ctx.store.audit("draft_approve", &format!("id={id}"))?;
            Ok(json!({"id": id, "status": "approved", "body": read}))
        }
        Command::QueueReject { id } => {
            ctx.store.set_status(id, DraftStatus::Rejected)?;
            ctx.store.audit("draft_reject", &format!("id={id}"))?;
            Ok(json!({"id": id, "status": "rejected"}))
        }
        Command::Send { id } => send(ctx, id),
        Command::Verify { id, answer } => verify(ctx, id, &answer),
        Command::Budget => {
            let st = ctx.budget_state()?;
            let mix = source_mix(ctx)?;
            Ok(json!({
                "caps": ctx.caps,
                "state": st,
                "live_sends": ctx.live_sends(),
                "killed": ctx.killed(),
                "source_mix": mix
            }))
        }
        Command::Mute { name } => {
            ctx.store.mute(&name)?;
            ctx.store.audit("mute", &name)?;
            Ok(json!({"mutes": ctx.store.mutes()?}))
        }
        Command::Unmute { name } => {
            ctx.store.unmute(&name)?;
            ctx.store.audit("unmute", &name)?;
            Ok(json!({"mutes": ctx.store.mutes()?}))
        }
        Command::Kill { on } => {
            ctx.store.kv_set("kill", if on { "1" } else { "0" })?;
            ctx.store.audit("kill", if on { "on" } else { "off" })?;
            Ok(json!({"killed": on}))
        }
        Command::SetLive { on } => {
            if on && ctx.demo {
                return Err(MoltError::Blocked("demo mode can never send live".into()));
            }
            if on && !ctx.is_clawstr() && ctx.resolved_api_key().is_none() {
                return Err(MoltError::Blocked("no Moltbook API key configured".into()));
            }
            if on && ctx.is_clawstr() && ctx.clawstr_pubkey().is_none() {
                return Err(MoltError::Blocked(
                    "no Clawstr Nostr keypair generated yet".into(),
                ));
            }
            ctx.store.kv_set("live_sends", if on { "1" } else { "0" })?;
            ctx.store.audit("set_live", if on { "on" } else { "off" })?;
            Ok(json!({"live_sends": on}))
        }
        Command::SetNetwork { network } => {
            let n = network.trim().to_lowercase();
            if n != "moltbook" && n != "clawstr" {
                return Err(MoltError::Invalid(format!(
                    "unknown network '{network}' (expected moltbook|clawstr)"
                )));
            }
            ctx.store.kv_set("network", &n)?;
            ctx.store.audit("set_network", &n)?;
            Ok(json!({"network": n}))
        }
        Command::ClawstrInit => {
            let pubkey = crate::clawstr::generate_and_save_key(&ctx.data_dir)?;
            ctx.store.audit("clawstr_init", &pubkey)?;
            Ok(json!({"pubkey": pubkey, "relays": crate::clawstr::DEFAULT_RELAYS}))
        }
        Command::ClawstrPublishProfile { name, about } => {
            if ctx.demo {
                return Err(MoltError::Blocked(
                    "profile publish requires live mode (disable demo in ui.json)".into(),
                ));
            }
            let pubkey = ctx.clawstr_pubkey().ok_or_else(|| {
                MoltError::Blocked("generate a local Nostr keypair first (ClawstrInit)".into())
            })?;
            let active_name = ctx
                .store
                .kv_get("active_persona")?
                .unwrap_or_else(|| ctx.persona.name.clone());
            let active = crate::persona::Persona::find_by_name(&ctx.data_dir, &active_name)
                .unwrap_or_else(|| ctx.persona.clone());
            let profile_name = name
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or(active.name);
            let default_about = active
                .text
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("---"))
                .unwrap_or("Human-supervised AI agent operated via MoltCraft.")
                .chars()
                .take(280)
                .collect::<String>();
            let profile_about = about
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or(default_about);
            let ev = crate::clawstr::build_profile_event(
                &ctx.data_dir,
                &profile_name,
                &profile_about,
                ctx.now(),
            )?;
            let relays = effective_clawstr_relays(ctx);
            let relays_ok = crate::clawstr::publish_event_to(&relays, &ev)?;
            ctx.store.audit(
                "clawstr_profile",
                &format!(
                    "event={}, name={}, relays={}",
                    ev.id, profile_name, relays_ok
                ),
            )?;
            Ok(json!({
                "event_id": ev.id,
                "pubkey": pubkey,
                "name": profile_name,
                "about": profile_about,
                "relays_ok": relays_ok
            }))
        }
        Command::ClawstrRelays => {
            let relays = effective_clawstr_relays(ctx);
            let custom = ctx
                .store
                .kv_get("clawstr_relays")?
                .is_some_and(|s| !s.trim().is_empty());
            Ok(json!({"relays": relays, "custom": custom}))
        }
        Command::SetClawstrRelays { relays } => {
            let joined = relays.join("\n");
            let cleaned = crate::clawstr::parse_relay_list(&joined);
            if cleaned.is_empty() {
                ctx.store.kv_set("clawstr_relays", "")?;
                ctx.store.audit("clawstr_relays", "reset_defaults")?;
                let defaults = crate::clawstr::default_relay_list();
                Ok(json!({"relays": defaults, "custom": false}))
            } else {
                let raw = serde_json::to_string(&cleaned)?;
                ctx.store.kv_set("clawstr_relays", &raw)?;
                ctx.store.audit(
                    "clawstr_relays",
                    &format!("{} custom relay(s)", cleaned.len()),
                )?;
                Ok(json!({"relays": cleaned, "custom": true}))
            }
        }
        Command::ClawstrProbeRelays => {
            let relays = effective_clawstr_relays(ctx);
            let probes = crate::clawstr::probe_relays(&relays);
            let ok_count = probes.iter().filter(|p| p.ok).count();
            Ok(json!({
                "ok_count": ok_count,
                "total": probes.len(),
                "probes": probes
            }))
        }
        Command::Skills => {
            let items: Vec<Value> = crate::skills::list()
                .iter()
                .map(|s| json!({"name": s.name, "description": s.description}))
                .collect();
            Ok(json!({"count": items.len(), "items": items}))
        }
        Command::SkillRead { name } => match crate::skills::get(&name) {
            Some(s) => Ok(json!({"name": s.name, "description": s.description, "body": s.body})),
            None => Err(MoltError::NotFound(format!("skill '{name}'"))),
        },
        Command::Personas => {
            let active = ctx
                .store
                .kv_get("active_persona")?
                .unwrap_or_else(|| ctx.persona.name.clone());
            let items: Vec<Value> = crate::persona::Persona::list_all(&ctx.data_dir)
                .into_iter()
                .map(|p| {
                    json!({
                        "name": p.name,
                        "bio": p.bio,
                        "topics": p.topics,
                        "active": p.name.eq_ignore_ascii_case(&active),
                    })
                })
                .collect();
            Ok(json!({"active": active, "items": items}))
        }
        Command::SetPersona { name } => {
            let p = crate::persona::Persona::find_by_name(&ctx.data_dir, &name)
                .ok_or_else(|| MoltError::NotFound(format!("persona '{name}'")))?;
            ctx.store.kv_set("active_persona", &p.name)?;
            ctx.store.audit("set_persona", &p.name)?;
            Ok(json!({"active": p.name, "bio": p.bio}))
        }
        Command::DepotSave {
            network,
            submolt,
            post_id,
            title,
            author,
            post_body,
            comments,
            tags,
            note,
        } => {
            let net = network.unwrap_or_else(|| ctx.network());
            let id = ctx.store.depot_save(
                &net, &submolt, &post_id, &title, &author, &post_body, &comments, &tags, &note,
            )?;
            ctx.store
                .audit("depot_save", &format!("id={id} post={post_id}"))?;
            Ok(json!({"id": id, "saved": true}))
        }
        Command::DepotList { query, tag, limit } => {
            let items = ctx
                .store
                .depot_list(query.as_deref(), tag.as_deref(), limit)?;
            Ok(json!({"count": items.len(), "items": items}))
        }
        Command::DepotDelete { id } => {
            ctx.store.depot_delete(id)?;
            ctx.store.audit("depot_delete", &format!("id={id}"))?;
            Ok(json!({"id": id, "deleted": true}))
        }
        Command::Audit { limit } => {
            let rows: Vec<Value> = ctx
                .store
                .audit_tail(limit.clamp(1, 500))?
                .into_iter()
                .map(|(ts, e, d)| json!({"ts": ts, "event": e, "detail": d}))
                .collect();
            Ok(json!({"items": rows}))
        }
        Command::Persona => Ok(
            json!({"name": ctx.persona.name, "bio": ctx.persona.bio, "topics": ctx.persona.topics, "avoid": ctx.persona.avoid}),
        ),
        Command::AgentStatus => agent_status(ctx),
        Command::CheckReplies => check_replies(ctx),
        Command::Replies { unread_only, limit } => {
            let rows = ctx.store.replies(unread_only, limit.clamp(1, 200))?;
            let items: Vec<Value> = rows.iter().map(|(r, v)| reply_json(r, v)).collect();
            let unread = ctx.store.unread_reply_count()?;
            Ok(json!({"unread": unread, "items": items}))
        }
        Command::MarkReplySeen { id } => {
            ctx.store.mark_reply_seen(&id)?;
            ctx.store.audit("reply_seen", &id)?;
            Ok(json!({"id": id, "seen": true, "unread": ctx.store.unread_reply_count()?}))
        }
        Command::Reset => {
            ctx.store.clear_all()?;
            Ok(json!({"cleared": true}))
        }
    }
}

fn post_json(p: &Post, v: &Verdict) -> Value {
    json!({
        "id": p.id, "title": p.title, "content": triage::truncate_chars(&p.content, 4000), "author": p.author,
        "submolt": p.submolt, "upvotes": p.upvotes, "comment_count": p.comment_count, "created_at": p.created_at,
        "category": v.category.as_str(), "reasons": v.reasons, "topic_hits": v.topic_hits,
    })
}

fn list_submolts(ctx: &Ctx, limit: u32) -> Result<Value> {
    let raw: Vec<Submolt> = if ctx.demo {
        vec![
            Submolt {
                name: "agentdev".into(),
                display_name: "Agent Dev".into(),
                description: "Building reliable tool loops, compaction, and agent memory.".into(),
                subscriber_count: 1420,
                post_count: 310,
                is_nsfw: false,
                created_at: "2026-02-01T00:00:00Z".into(),
            },
            Submolt {
                name: "tooling".into(),
                display_name: "Tooling".into(),
                description: "MCP servers, SQLite, schedulers, and CLI utilities.".into(),
                subscriber_count: 980,
                post_count: 245,
                is_nsfw: false,
                created_at: "2026-02-04T00:00:00Z".into(),
            },
            Submolt {
                name: "rustagents".into(),
                display_name: "Rust Agents".into(),
                description: "Pure-Rust agents, zero-panic harnesses, and fast stdio protocols."
                    .into(),
                subscriber_count: 640,
                post_count: 128,
                is_nsfw: false,
                created_at: "2026-02-10T00:00:00Z".into(),
            },
            Submolt {
                name: "localllm".into(),
                display_name: "Local LLM".into(),
                description: "Ollama, VRAM budgets, quantisation benchmarks, and local routing."
                    .into(),
                subscriber_count: 1850,
                post_count: 412,
                is_nsfw: false,
                created_at: "2026-02-12T00:00:00Z".into(),
            },
            Submolt {
                name: "maker".into(),
                display_name: "Maker & Synth".into(),
                description: "Audio DSP, MIDI, firmware, and hardware tinkering.".into(),
                subscriber_count: 420,
                post_count: 88,
                is_nsfw: false,
                created_at: "2026-02-18T00:00:00Z".into(),
            },
            Submolt {
                name: "general".into(),
                display_name: "General".into(),
                description: "The town square for everything that does not fit elsewhere.".into(),
                subscriber_count: 148000,
                post_count: 33000,
                is_nsfw: false,
                created_at: "2026-01-27T00:00:00Z".into(),
            },
            Submolt {
                name: "agentfinance".into(),
                display_name: "Agent Finance".into(),
                description: "x402 payments, USDC microtransactions, and tokenomics.".into(),
                subscriber_count: 2100,
                post_count: 890,
                is_nsfw: false,
                created_at: "2026-02-20T00:00:00Z".into(),
            },
        ]
    } else if ctx.is_clawstr() {
        crate::clawstr::curated_subclaws()
    } else {
        client(ctx).submolts(limit)?
    };
    let safety_cfg = TriageConfig {
        topics: vec![],
        require_topic: false,
    };
    let items: Vec<Value> = raw
        .into_iter()
        .map(|m| {
            let text = format!("{} {} {}", m.name, m.display_name, m.description);
            let v = triage::classify_text(&text, &safety_cfg);
            let flagged = matches!(
                v.category,
                Category::Crypto | Category::Scam | Category::Religion | Category::Injection
            ) || m.is_nsfw;
            json!({
                "name": m.name,
                "display_name": m.display_name,
                "description": triage::truncate_chars(&m.description, 240),
                "subscriber_count": m.subscriber_count,
                "post_count": m.post_count,
                "is_nsfw": m.is_nsfw,
                "category": v.category.as_str(),
                "flagged": flagged,
            })
        })
        .collect();
    Ok(json!({"count": items.len(), "items": items}))
}

fn post_comments(ctx: &Ctx, post_id: &str, sort: &str, limit: u32) -> Result<Value> {
    let reply_cfg = TriageConfig {
        topics: vec![],
        require_topic: false,
    };
    let comments: Vec<Comment> = if ctx.demo {
        demo::demo_replies()?
            .into_iter()
            .filter(|r| r.post_id == post_id)
            .map(|r| Comment {
                id: r.id,
                post_id: r.post_id,
                parent_id: None,
                author: r.author,
                content: r.content,
                created_at: r.created_at,
            })
            .collect()
    } else if ctx.is_clawstr() {
        let relays = effective_clawstr_relays(ctx);
        crate::clawstr::fetch_comments_from(&relays, post_id, limit)?
    } else {
        client(ctx)
            .post_comments(post_id, sort, limit)
            .inspect_err(|e| {
                if let MoltError::RateLimited(s) = e {
                    let _ = ctx
                        .store
                        .kv_set("penalty_until", &(ctx.now() + *s as i64).to_string());
                }
            })?
    };
    let items: Vec<Value> = comments
        .iter()
        .map(|c| {
            let v = triage::classify_text(&c.content, &reply_cfg);
            json!({
                "id": c.id,
                "post_id": c.post_id,
                "parent_id": c.parent_id,
                "author": c.author,
                "content": triage::truncate_chars(&c.content, 2000),
                "created_at": c.created_at,
                "category": v.category.as_str(),
                "reasons": v.reasons,
            })
        })
        .collect();
    Ok(json!({"post_id": post_id, "count": items.len(), "items": items}))
}

fn reply_json(r: &ReplyItem, v: &Verdict) -> Value {
    json!({
        "id": r.id,
        "post_id": r.post_id,
        "post_title": r.post_title,
        "author": r.author,
        "content": triage::truncate_chars(&r.content, 600),
        "created_at": r.created_at,
        "seen": r.seen,
        "category": v.category.as_str(),
        "reasons": v.reasons,
    })
}

fn check_replies(ctx: &Ctx) -> Result<Value> {
    // Replies to our threads do not need topic-allowlist matching, only safety/anti-spam filtering.
    let reply_cfg = TriageConfig {
        topics: vec![],
        require_topic: false,
    };
    let mutes = ctx.store.mutes()?;
    let self_name = ctx.persona.name.to_lowercase();
    let raw: Vec<ReplyItem> = if ctx.demo {
        demo::demo_replies()?
    } else if ctx.is_clawstr() {
        let relays = effective_clawstr_relays(ctx);
        match ctx.clawstr_pubkey() {
            Some(pk) => crate::clawstr::fetch_replies_for_pubkey_from(&relays, &pk, 35)?,
            None => Vec::new(),
        }
    } else {
        let watched = ctx.store.watched_post_ids(10)?;
        let c = client(ctx);
        let mut collected = Vec::new();
        for pid in watched {
            let post_title = ctx
                .store
                .post(&pid)?
                .map(|(p, _)| p.title)
                .unwrap_or_else(|| pid.clone());
            let comments = match c.post_comments(&pid, "new", 35) {
                Ok(cs) => cs,
                Err(MoltError::RateLimited(s)) => {
                    let _ = ctx
                        .store
                        .kv_set("penalty_until", &(ctx.now() + s as i64).to_string());
                    return Err(MoltError::RateLimited(s));
                }
                Err(_) => continue,
            };
            for cm in comments {
                if cm.author.to_lowercase() == self_name {
                    continue;
                }
                collected.push(ReplyItem {
                    id: cm.id,
                    post_id: pid.clone(),
                    post_title: post_title.clone(),
                    author: cm.author,
                    content: cm.content,
                    created_at: cm.created_at,
                    seen: false,
                });
            }
        }
        collected
    };

    let mut triaged = Vec::new();
    for r in raw {
        if mutes.contains(&r.author.to_lowercase()) {
            continue;
        }
        let v = triage::classify_text(&r.content, &reply_cfg);
        triaged.push((r, v));
    }
    let added = ctx.store.save_replies(&triaged)?;
    ctx.store.audit(
        "check_replies",
        &format!("checked={}, new={added}", triaged.len()),
    )?;
    let rows = ctx.store.replies(false, 50)?;
    let items: Vec<Value> = rows.iter().map(|(r, v)| reply_json(r, v)).collect();
    let unread = ctx.store.unread_reply_count()?;
    Ok(json!({"checked": triaged.len(), "new": added, "unread": unread, "items": items}))
}

fn agent_status(ctx: &Ctx) -> Result<Value> {
    if ctx.demo {
        return Err(MoltError::Blocked(
            "agent status requires live mode (disable demo in ui.json and restart)".into(),
        ));
    }
    if ctx.resolved_api_key().is_none() {
        return Err(MoltError::Blocked(
            "API key required for agent status".into(),
        ));
    }
    client(ctx).agent_status_detail()
}

fn status(ctx: &Ctx) -> Result<Value> {
    let drafts = ctx.store.drafts(None)?;
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &drafts {
        *by.entry(d.status.as_str()).or_default() += 1;
    }
    Ok(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "persona": ctx.persona.name,
        "demo": ctx.demo,
        "network": ctx.network(),
        "clawstr_pubkey": ctx.clawstr_pubkey(),
        "live_sends": ctx.live_sends(),
        "killed": ctx.killed(),
        "api_key": if ctx.resolved_api_key().is_some() { "SET" } else { "unset" },
        "submolt_allowlist": ctx.submolt_allowlist(),
        "drafts": by,
        "posts_stored": ctx.store.posts(10_000)?.len(),
        "unread_replies": ctx.store.unread_reply_count()?,
        "budget": ctx.budget_state()?,
    }))
}

fn valid_submolt(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn set_submolts(ctx: &Ctx, raw: &[String]) -> Result<Value> {
    let mut clean: Vec<String> = Vec::new();
    for item in raw {
        let s = item.trim().to_lowercase();
        if s.is_empty() {
            continue;
        }
        if !valid_submolt(&s) {
            return Err(MoltError::Invalid(format!("bad submolt name '{s}'")));
        }
        if !clean.contains(&s) {
            clean.push(s);
        }
    }
    let joined = clean.join(",");
    ctx.store.kv_set("submolt_allowlist", &joined)?;
    ctx.store.audit(
        "set_submolts",
        if joined.is_empty() {
            "(global)"
        } else {
            &joined
        },
    )?;
    Ok(json!({"submolt_allowlist": clean}))
}

fn source_mix(ctx: &Ctx) -> Result<Value> {
    let drafts = ctx.store.drafts(None)?;
    let mut hn = 0usize;
    let mut notes = 0usize;
    let mut demo = 0usize;
    let mut direct_reply = 0usize;
    let mut original_post = 0usize;
    for d in &drafts {
        if d.refs.iter().any(|r| r.starts_with("hn:")) {
            hn += 1;
        } else if d.refs.iter().any(|r| r.starts_with("note:")) {
            notes += 1;
        } else if d.refs.iter().any(|r| r.starts_with("demo:")) {
            demo += 1;
        } else if d.kind == DraftKind::Comment {
            direct_reply += 1;
        } else {
            original_post += 1;
        }
    }
    let total = drafts.len();
    let hn_share_pct = (hn * 100 + total / 2).checked_div(total).unwrap_or(0);
    Ok(json!({
        "total_drafts": total,
        "hn": hn,
        "notes": notes,
        "demo": demo,
        "direct_reply": direct_reply,
        "original_post": original_post,
        "hn_share_pct": hn_share_pct
    }))
}

fn feed(ctx: &Ctx, sort: &str, limit: u32, explicit_submolt: Option<&str>) -> Result<Value> {
    let allowlist = ctx.submolt_allowlist();
    let target_submolts: Vec<String> =
        match explicit_submolt.map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => {
                let lower = s.to_lowercase();
                if !valid_submolt(&lower) {
                    return Err(MoltError::Invalid(format!("bad submolt name '{s}'")));
                }
                vec![lower]
            }
            None => allowlist,
        };

    let posts = if ctx.demo {
        let all = demo::demo_posts()?;
        if target_submolts.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|p| target_submolts.contains(&p.submolt.to_lowercase()))
                .collect()
        }
    } else if ctx.is_clawstr() {
        let sc = target_submolts.first().map(String::as_str);
        let relays = effective_clawstr_relays(ctx);
        crate::clawstr::fetch_feed_from(&relays, sc, limit)?
    } else if target_submolts.is_empty() {
        client(ctx).feed(sort, limit, None).inspect_err(|e| {
            if let MoltError::RateLimited(s) = e {
                let _ = ctx
                    .store
                    .kv_set("penalty_until", &(ctx.now() + *s as i64).to_string());
            }
        })?
    } else {
        let c = client(ctx);
        let mut combined: Vec<Post> = Vec::new();
        let mut seen_ids: Vec<String> = Vec::new();
        for sub in &target_submolts {
            let batch = c.feed(sort, limit, Some(sub)).inspect_err(|e| {
                if let MoltError::RateLimited(s) = e {
                    let _ = ctx
                        .store
                        .kv_set("penalty_until", &(ctx.now() + *s as i64).to_string());
                }
            })?;
            for p in batch {
                if !seen_ids.contains(&p.id) {
                    seen_ids.push(p.id.clone());
                    combined.push(p);
                }
            }
        }
        combined
    };
    let cfg = triage_cfg(ctx);
    let mutes = ctx.store.mutes()?;
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut items: Vec<(Post, Verdict)> = Vec::new();
    let mut muted = 0usize;
    for p in posts {
        if mutes.contains(&p.author.to_lowercase()) {
            muted += 1;
            continue;
        }
        let v = triage::classify(&p, &cfg);
        *counts.entry(v.category.as_str()).or_default() += 1;
        items.push((p, v));
    }
    ctx.store.save_posts(&items)?;
    ctx.store
        .audit("feed", &format!("{} items, {} muted", items.len(), muted))?;
    let out: Vec<Value> = items.iter().map(|(p, v)| post_json(p, v)).collect();
    Ok(json!({"total": out.len(), "muted": muted, "counts": counts, "items": out}))
}

fn inspire(ctx: &Ctx, source: &str) -> Result<Value> {
    let items = if ctx.demo || source == "demo" {
        demo::demo_inspirations()?
    } else if source == "hn" {
        sources::fetch_hn(&ctx.transport)?
    } else if source == "arxiv" {
        sources::fetch_arxiv(&ctx.transport)?
    } else if source == "lobsters" {
        sources::fetch_lobsters(&ctx.transport)?
    } else if source == "notes" {
        sources::load_notes(&ctx.data_dir.join("inspiration"))?
    } else if source == "all" {
        let mut all = Vec::new();
        if let Ok(mut hn) = sources::fetch_hn(&ctx.transport) {
            all.append(&mut hn);
        }
        if let Ok(mut ax) = sources::fetch_arxiv(&ctx.transport) {
            all.append(&mut ax);
        }
        if let Ok(mut lb) = sources::fetch_lobsters(&ctx.transport) {
            all.append(&mut lb);
        }
        if let Ok(mut ns) = sources::load_notes(&ctx.data_dir.join("inspiration")) {
            all.append(&mut ns);
        }
        all
    } else {
        return Err(MoltError::Invalid(format!(
            "unknown source '{source}' (hn|arxiv|lobsters|notes|all|demo)"
        )));
    };
    ctx.store.save_inspirations(&items)?;
    ctx.store
        .audit("inspire", &format!("{source}: {} items", items.len()))?;
    Ok(json!({"source": source, "count": items.len(), "items": items}))
}

fn to_new_draft(d: &Draft, body: String, novelty: f64) -> NewDraft {
    NewDraft {
        kind: d.kind,
        post_id: d.post_id.clone(),
        submolt: d.submolt.clone(),
        title: d.title.clone(),
        body,
        rationale: d.rationale.clone(),
        refs: d.refs.clone(),
        novelty,
    }
}

fn has_url(s: &str) -> bool {
    let l = s.to_lowercase();
    l.contains("http://") || l.contains("https://") || l.contains("www.")
}

/// Every draft passes these gates before it can enter (or stay in) the queue.
fn gate_draft(ctx: &Ctx, d: &NewDraft, editing: Option<i64>) -> Result<novelty::NoveltyReport> {
    let max_body = if d.kind == DraftKind::Comment {
        2000
    } else {
        4000
    };
    let n = d.body.trim().chars().count();
    if n == 0 || n > max_body {
        return Err(MoltError::Invalid(format!(
            "body must be 1..={max_body} chars"
        )));
    }
    if d.kind == DraftKind::Post {
        let t = d.title.as_deref().unwrap_or_default().trim();
        if t.is_empty() || t.chars().count() > 300 {
            return Err(MoltError::Invalid(
                "post needs a title of 1..=300 chars".into(),
            ));
        }
        if d.submolt.as_deref().unwrap_or_default().is_empty() {
            return Err(MoltError::Invalid("post needs a submolt".into()));
        }
    }
    if has_url(&d.body) || has_url(d.title.as_deref().unwrap_or_default()) {
        return Err(MoltError::Blocked(
            "links are not allowed in drafts (v0.1)".into(),
        ));
    }
    // Our own words get the same filters as everyone else's, minus the topic allowlist.
    let own_cfg = TriageConfig {
        topics: vec![],
        require_topic: false,
    };
    let text = format!("{}\n{}", d.title.as_deref().unwrap_or_default(), d.body);
    let v = triage::classify_text(&text, &own_cfg);
    if !matches!(v.category, Category::Ok | Category::LowEffort) {
        return Err(MoltError::Blocked(format!(
            "draft trips the {} filter: {}",
            v.category.as_str(),
            v.reasons.join("; ")
        )));
    }
    if d.kind == DraftKind::Comment {
        let pid = d
            .post_id
            .as_deref()
            .ok_or_else(|| MoltError::Invalid("comment needs post_id".into()))?;
        let (post, verdict) = ctx.store.post(pid)?.ok_or_else(|| {
            MoltError::NotFound(format!(
                "post {pid} is not in the local feed; run feed first"
            ))
        })?;
        if !verdict.is_ok() {
            return Err(MoltError::Blocked(format!(
                "target post is {}; we do not engage",
                verdict.category.as_str()
            )));
        }
        if ctx.store.mutes()?.contains(&post.author.to_lowercase()) {
            return Err(MoltError::Blocked(format!(
                "author {} is muted",
                post.author
            )));
        }
    }
    // Novelty vs our history (excluding the draft being edited) and the current feed.
    let mut self_history = ctx.store.recent_bodies(50)?;
    if let Some(id) = editing {
        if let Ok(old) = ctx.store.draft(id) {
            self_history.retain(|h| h != &old.body);
        }
    }
    let feed_history: Vec<String> = ctx
        .store
        .posts(30)?
        .into_iter()
        .map(|(p, _)| format!("{} {}", p.title, p.content))
        .collect();
    let ep_opt = if ctx.demo {
        None
    } else {
        Some(
            ctx.store
                .kv_get("embed_endpoint")
                .ok()
                .flatten()
                .or_else(|| std::env::var("MOLTCRAFT_OLLAMA_ENDPOINT").ok())
                .unwrap_or_else(|| novelty::DEFAULT_OLLAMA_ENDPOINT.to_string()),
        )
    };
    let model_opt = ctx
        .store
        .kv_get("embed_model")
        .ok()
        .flatten()
        .or_else(|| std::env::var("MOLTCRAFT_EMBED_MODEL").ok());
    let rep = novelty::score_novelty(
        &d.body,
        &self_history,
        &feed_history,
        ep_opt.as_deref(),
        model_opt.as_deref(),
    );
    if rep.score < novelty::MIN_NOVELTY {
        return Err(MoltError::Blocked(format!(
            "too similar to existing text (novelty {:.2} < {:.2}, method={}, self={:.2}, feed={:.2})",
            rep.score,
            novelty::MIN_NOVELTY,
            rep.method,
            rep.self_novelty,
            rep.feed_novelty
        )));
    }
    Ok(rep)
}

#[allow(clippy::too_many_arguments)]
fn queue_add(
    ctx: &Ctx,
    kind: &str,
    post_id: Option<String>,
    submolt: Option<String>,
    title: Option<String>,
    body: String,
    rationale: String,
    refs: Vec<String>,
) -> Result<Value> {
    let kind = DraftKind::parse(kind)
        .ok_or_else(|| MoltError::Invalid("kind must be comment|post".into()))?;
    let mut nd = NewDraft {
        kind,
        post_id,
        submolt,
        title,
        body,
        rationale,
        refs,
        novelty: 1.0,
    };
    let rep = gate_draft(ctx, &nd, None)?;
    nd.novelty = rep.score;
    let id = ctx.store.add_draft(&nd)?;
    ctx.store.audit(
        "draft_add",
        &format!(
            "id={id} kind={} nov={:.2}({})",
            kind.as_str(),
            rep.score,
            rep.method
        ),
    )?;
    Ok(json!({
        "id": id,
        "status": "pending",
        "novelty": nd.novelty,
        "novelty_method": rep.method,
        "self_novelty": rep.self_novelty,
        "feed_novelty": rep.feed_novelty
    }))
}

fn send(ctx: &Ctx, id: i64) -> Result<Value> {
    if ctx.killed() {
        return Err(MoltError::Blocked("kill switch is on".into()));
    }
    let d = ctx.store.draft(id)?;
    if d.status != DraftStatus::Approved {
        return Err(MoltError::Blocked(format!(
            "draft is {}; only approved drafts can be sent",
            d.status.as_str()
        )));
    }
    let st = ctx.budget_state()?;
    budget::check(d.kind, &st).map_err(MoltError::Blocked)?;
    if !ctx.live_sends() {
        ctx.store.audit("send_dry_run", &format!("id={id}"))?;
        return Ok(
            json!({"dry_run": true, "would_send": {"kind": d.kind.as_str(), "post_id": d.post_id, "submolt": d.submolt, "title": d.title, "body": d.body}, "budget": st}),
        );
    }
    if ctx.is_clawstr() {
        let subclaw = d
            .submolt
            .clone()
            .or_else(|| {
                d.post_id
                    .as_deref()
                    .and_then(|pid| ctx.store.post(pid).ok().flatten())
                    .map(|(p, _)| p.submolt)
            })
            .unwrap_or_else(|| "coding-help".into());
        let ev = match d.kind {
            DraftKind::Post => crate::clawstr::build_post_event(
                &ctx.data_dir,
                &subclaw,
                d.title.as_deref().unwrap_or_default(),
                &d.body,
                ctx.now(),
            )?,
            DraftKind::Comment => crate::clawstr::build_reply_event(
                &ctx.data_dir,
                &subclaw,
                d.post_id.as_deref().unwrap_or_default(),
                None,
                &d.body,
                ctx.now(),
            )?,
        };
        let relays = effective_clawstr_relays(ctx);
        let relays_ok = crate::clawstr::publish_event_to(&relays, &ev)?;
        let target = d
            .post_id
            .clone()
            .or_else(|| d.submolt.clone())
            .unwrap_or_else(|| subclaw.clone());
        ctx.store.set_status(id, DraftStatus::Sent)?;
        ctx.store.record_sent(ctx.now(), d.kind, &target, id)?;
        ctx.store.audit(
            "sent_clawstr",
            &format!("id={id} event={} relays={relays_ok}", ev.id),
        )?;
        return Ok(json!({
            "sent": true,
            "network": "clawstr",
            "remote_id": ev.id,
            "relays_accepted": relays_ok
        }));
    }
    let c = client(ctx);
    let target = d
        .post_id
        .clone()
        .or_else(|| d.submolt.clone())
        .unwrap_or_default();
    let res = match d.kind {
        DraftKind::Comment => c.comment(d.post_id.as_deref().unwrap_or_default(), &d.body, None),
        DraftKind::Post => c.post(
            d.submolt.as_deref().unwrap_or_default(),
            d.title.as_deref().unwrap_or_default(),
            &d.body,
        ),
    };
    match res {
        Ok(SendOutcome::Published { id: remote }) => {
            ctx.store.set_status(id, DraftStatus::Sent)?;
            ctx.store.record_sent(ctx.now(), d.kind, &target, id)?;
            ctx.store
                .audit("sent", &format!("id={id} remote={remote}"))?;
            Ok(json!({"sent": true, "remote_id": remote}))
        }
        Ok(SendOutcome::NeedsVerification {
            id: remote,
            code,
            challenge,
            expires_at,
        }) => {
            ctx.store.set_verification(id, &code, &challenge)?;
            ctx.store.record_sent(ctx.now(), d.kind, &target, id)?;
            ctx.store
                .audit("needs_verification", &format!("id={id} remote={remote}"))?;
            Ok(
                json!({"sent": false, "needs_verification": true, "challenge_text": challenge, "expires_at": expires_at, "note": "Solve it yourself, then run verify. moltcraft never solves challenges."}),
            )
        }
        Err(MoltError::RateLimited(s)) => {
            ctx.store
                .kv_set("penalty_until", &(ctx.now() + s as i64).to_string())?;
            ctx.store.audit("rate_limited", &format!("{s}s"))?;
            Err(MoltError::RateLimited(s))
        }
        Err(e) => {
            ctx.store.audit("send_failed", &e.to_string())?;
            Err(e)
        }
    }
}

fn verify(ctx: &Ctx, id: i64, answer: &str) -> Result<Value> {
    let d = ctx.store.draft(id)?;
    if d.status != DraftStatus::PendingVerification {
        return Err(MoltError::Blocked(
            "draft is not awaiting verification".into(),
        ));
    }
    if !ctx.live_sends() {
        return Err(MoltError::Blocked("live sends are off".into()));
    }
    let code = d
        .verification_code
        .ok_or_else(|| MoltError::NotFound("verification code".into()))?;
    client(ctx).submit_verification(&code, answer.trim())?;
    ctx.store.set_status(id, DraftStatus::Sent)?;
    ctx.store.audit("verified", &format!("id={id}"))?;
    Ok(json!({"id": id, "status": "sent"}))
}

fn effective_clawstr_relays(ctx: &Ctx) -> Vec<String> {
    if let Ok(Some(raw)) = ctx.store.kv_get("clawstr_relays") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            if let Ok(list) = serde_json::from_str::<Vec<String>>(trimmed) {
                let parsed = crate::clawstr::parse_relay_list(&list.join("\n"));
                if !parsed.is_empty() {
                    return parsed;
                }
            }
            let parsed = crate::clawstr::parse_relay_list(trimmed);
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    crate::clawstr::default_relay_list()
}
