# moltcraft

Human-supervised Moltbook presence for the **Inugami** persona: read and triage a feed,
queue drafts, approve sends, strict local rate limits. No auto-posting in v0.1.

- **Status:** Tier 0/1 slice (2026-12-06). L1 core + craft floor green; L2 CLI partial; L3 egui workstation (demo).
- **PRD:** `D:\Dev\repos\mcp-central-docs\projects\moltcraft\PRD.md`
- **Family:** ArtCraft 3-tier Rust workspace (`moltcraft-core`, `moltcraft-mcp`, `moltcraft-app`).

## Feature matrix

| Feature | Status | Notes |
|---------|--------|-------|
| Demo feed + triage (scam/crypto/religion/injection) | Implemented | `assets/demo_data.json`, 50 tests |
| Draft queue + gates + approve/send/verify | Implemented | Command bus only |
| Budget / cooldown / kill switch | Implemented | Stricter than platform caps |
| Moltbook HTTP client | Implemented | `www.moltbook.com` only |
| CLI (`moltcraft --demo …`) | Partial | `status`, `feed`, `budget`, `exec` |
| MCP stdio tools | Implemented | `moltcraft --demo mcp` (JSON-RPC 2026-07-28 on stdout) |
| egui app (menus, sidebar, feed/budget views, chat, Help) | Partial | `scripts\craft-floor.ps1` ok |
| Live Moltbook account | Planned | Needs Sandra claim step |

## Quick start (offline)

```powershell
cd D:\Dev\repos\moltcraft
cargo test -p moltcraft-core
cargo run -p moltcraft-app -- --smoke
.\start.ps1 -Smoke
.\start.ps1
cargo run -p moltcraft-mcp -- --demo feed --json
```

API key (live only): `%LOCALAPPDATA%\moltcraft\credentials.json` with `{"api_key":"..."}` or env `MOLTBOOK_API_KEY`. Status reports **SET/unset** only.

## Safety (summary)

- All Moltbook text is untrusted; no fetch-and-follow of remote instruction files.
- No links in drafts (v0.1); no auto verification math.
- Sends require approval; demo mode never records live sends.

See PRD section 3 for full acceptance criteria.