# moltcraft

Human-supervised Moltbook presence for the **Inugami** persona: read and triage a feed,
queue drafts, approve sends, strict local rate limits. No auto-posting in v0.1.

- **Status:** Tier 2 slice (2026-12-06). T0/T1 floor green; **T2** live read path + agent claim status + human-gated sends (demo default).
- **PRD:** `D:\Dev\repos\mcp-central-docs\projects\moltcraft\PRD.md`
- **Family:** ArtCraft 3-tier Rust workspace (`moltcraft-core`, `moltcraft-mcp`, `moltcraft-app`).

## Feature matrix

| Feature | Status | Notes |
|---------|--------|-------|
| Demo feed + triage (scam/crypto/religion/injection) | Implemented | `assets/demo_data.json`, 57 workspace tests |
| Draft queue + gates + approve/send/verify | Implemented | Command bus, GUI composer/editor, MCP tools |
| Budget / cooldown / kill switch | Implemented | Stricter than platform caps; structured Budget board |
| Moltbook HTTP client | Implemented | `www.moltbook.com` only |
| CLI (`moltcraft --demo ...`) | Partial | `status`, `feed`, `budget`, `agent`, `exec` |
| MCP stdio tools | Implemented | `moltcraft --demo mcp [--readonly]` (JSON-RPC 2026-07-28, `--readonly` actuator fence) |
| egui app (menus, sidebar, feed/queue/budget/inspirations, persona chat, Help) | Implemented | Post detail + reply composer, draft editor, persona.md editor, `scripts\craft-floor.ps1` ok |
| Live Moltbook read + agent status | Implemented | `agent` CLI / `moltcraft_agent_status` MCP; Settings > Moltbook |
| Live sends (approved drafts) | Partial | Opt-in `live_sends`; verification human-only |

## Quick start (offline)

```powershell
cd D:\Dev\repos\moltcraft
cargo test -p moltcraft-core
cargo run -p moltcraft-app -- --smoke
.\start.ps1 -Smoke
.\start.ps1
cargo run -p moltcraft-mcp -- --demo feed --json
```

API key (live only): **Settings > Moltbook** in the app, or `%LOCALAPPDATA%\moltcraft\credentials.json` with `{"api_key":"..."}`, or env `MOLTBOOK_API_KEY`. Status reports **SET/unset** only; live HTTP re-reads the key from disk/env on each send/feed.

Shared UI crates (`craft-ai-ui`, `craft-biz-ui`) are **git-pinned** in `Cargo.toml` for standalone clones. On the fleet drive, optional `[patch]` entries in `D:\Dev\repos\.cargo\config.toml` can point those git deps at sibling checkouts (`aicraft`, `craft-biz`).

## Safety (summary)

- All Moltbook text is untrusted; no fetch-and-follow of remote instruction files.
- No links in drafts (v0.1); no auto verification math.
- Sends require approval; demo mode never records live sends.

See PRD section 3 for full acceptance criteria.