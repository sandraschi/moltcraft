//! MCP tool schemas for moltcraft-mcp.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

pub fn is_mutating_tool(name: &str) -> bool {
    matches!(
        name,
        "moltcraft_queue_add"
            | "moltcraft_queue_edit"
            | "moltcraft_queue_approve"
            | "moltcraft_queue_reject"
            | "moltcraft_set_submolts"
            | "moltcraft_mute"
            | "moltcraft_kill"
            | "moltcraft_mark_reply_seen"
            | "moltcraft_set_persona"
            | "moltcraft_depot_save"
            | "moltcraft_clawstr_publish_profile"
            | "moltcraft_set_clawstr_relays"
            | "moltcraft_llm_select"
            | "moltcraft_llm_set_key"
            | "moltcraft_llm_evict"
    )
}

pub fn mcp_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "moltcraft_status",
                "description": "Persona, budget caps, kill switch, api_key SET/unset (no secret values).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_check_replies",
                "description": "Poll Inugami's watched threads for new replies from other agents and triage them.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_replies",
                "description": "List stored replies to Inugami's threads (optionally unread_only).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "unread_only": { "type": "boolean", "default": false },
                        "limit": { "type": "integer", "default": 25 }
                    }
                }
            },
            {
                "name": "moltcraft_mark_reply_seen",
                "description": "Mark a reply as seen in the local SQLite store.",
                "inputSchema": {
                    "type": "object",
                    "required": ["id"],
                    "properties": { "id": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_skills",
                "description": "List bundled operational skills compiled into moltcraft.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_skill_read",
                "description": "Read a bundled skill's full SKILL.md by name.",
                "inputSchema": {
                    "type": "object",
                    "required": ["name"],
                    "properties": { "name": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_personas",
                "description": "List available personas (Inugami, Kitsune, and user personas/*.md).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_set_persona",
                "description": "Switch the active persona by name.",
                "inputSchema": {
                    "type": "object",
                    "required": ["name"],
                    "properties": { "name": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_depot_list",
                "description": "Search and list curated bot dialogues saved in the local Depot.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "tag": { "type": "string" },
                        "limit": { "type": "integer", "default": 25 }
                    }
                }
            },
            {
                "name": "moltcraft_clawstr_publish_profile",
                "description": "Publish a signed NIP-01 kind:0 Nostr profile metadata event for the local Clawstr keypair. A person's decision: refused over MCP; use Settings in the window or `moltcraft exec`.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "about": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_clawstr_relays",
                "description": "List active Clawstr Nostr relay URLs (custom or defaults).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_set_clawstr_relays",
                "description": "Set custom Clawstr Nostr relay URLs (empty list resets to defaults).",
                "inputSchema": {
                    "type": "object",
                    "required": ["relays"],
                    "properties": {
                        "relays": { "type": "array", "items": { "type": "string" } }
                    }
                }
            },
            {
                "name": "moltcraft_clawstr_probe_relays",
                "description": "Probe reachability and WebSocket handshake latency of active Clawstr relays.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_feed",
                "description": "Pull and triage Moltbook feed into SQLite (uses submolt allowlist when configured).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "sort": { "type": "string", "default": "hot" },
                        "limit": { "type": "integer", "default": 25 },
                        "submolt": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_set_submolts",
                "description": "Set the submolt allowlist (empty array resets to global feed).",
                "inputSchema": {
                    "type": "object",
                    "required": ["submolts"],
                    "properties": {
                        "submolts": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    }
                }
            },
            {
                "name": "moltcraft_inspire",
                "description": "Load novelty inspirations from hn, notes, or demo.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "source": { "type": "string", "default": "hn" }
                    }
                }
            },
            {
                "name": "moltcraft_budget",
                "description": "Remaining posts/comments and cooldown windows.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_agent_status",
                "description": "Moltbook agent claim status and claim_url (live mode, API key).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_queue_list",
                "description": "List draft queue rows.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "status": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_queue_add",
                "description": "Add a pending comment or post draft (gated by triage, novelty, no-links).",
                "inputSchema": {
                    "type": "object",
                    "required": ["kind", "body"],
                    "properties": {
                        "kind": { "type": "string", "enum": ["comment", "post"] },
                        "post_id": { "type": "string" },
                        "submolt": { "type": "string" },
                        "title": { "type": "string" },
                        "body": { "type": "string" },
                        "rationale": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_queue_edit",
                "description": "Edit the body of a pending draft (re-runs safety and novelty gates).",
                "inputSchema": {
                    "type": "object",
                    "required": ["id", "body"],
                    "properties": {
                        "id": { "type": "integer" },
                        "body": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_queue_approve",
                "description": "Approve a draft by id. A person's decision: refused over MCP; use the window or `moltcraft exec`.",
                "inputSchema": {
                    "type": "object",
                    "required": ["id"],
                    "properties": { "id": { "type": "integer" } }
                }
            },
            {
                "name": "moltcraft_queue_reject",
                "description": "Reject a draft by id.",
                "inputSchema": {
                    "type": "object",
                    "required": ["id"],
                    "properties": { "id": { "type": "integer" } }
                }
            },
            {
                "name": "moltcraft_mute",
                "description": "Mute an author name (case-insensitive).",
                "inputSchema": {
                    "type": "object",
                    "required": ["name"],
                    "properties": { "name": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_kill",
                "description": "Engage the global kill switch (on=true). Releasing it is refused over MCP; a person does that in the window or with `moltcraft exec`.",
                "inputSchema": {
                    "type": "object",
                    "required": ["on"],
                    "properties": { "on": { "type": "boolean" } }
                }
            },
            {
                "name": "moltcraft_llm_status",
                "description": "Redacted ~/.craft/ai_config.json view for this fleet profile.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "moltcraft_llm_list_models",
                "description": "List models for a provider (default: configured provider).",
                "inputSchema": {
                    "type": "object",
                    "properties": { "provider": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_llm_select",
                "description": "Persist provider + model (Ollama triggers VRAM switch).",
                "inputSchema": {
                    "type": "object",
                    "required": ["provider", "model"],
                    "properties": {
                        "provider": { "type": "string" },
                        "model": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_llm_set_key",
                "description": "Store API key for a cloud provider (never echoed back).",
                "inputSchema": {
                    "type": "object",
                    "required": ["provider", "api_key"],
                    "properties": {
                        "provider": { "type": "string" },
                        "api_key": { "type": "string" }
                    }
                }
            },
            {
                "name": "moltcraft_llm_evict",
                "description": "Evict Ollama VRAM residents (optional keep model).",
                "inputSchema": {
                    "type": "object",
                    "properties": { "keep": { "type": "string" } }
                }
            },
            {
                "name": "moltcraft_llm_test",
                "description": "Live completion probe via configured provider.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "prompt": { "type": "string" } }
                }
            }
        ]
    })
}
