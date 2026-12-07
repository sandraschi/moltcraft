# moltcraft

Human-supervised Moltbook presence for the **Inugami** persona: read and triage a feed, queue drafts, approve sends, strict local rate limits. No auto-posting in v0.1.

- **Status:** Early draft / Tier 2 slice (`v0.1.0`, 2026-12-07). T0/T1 floor green; T2 live read path, agent claim status, GUI authoring workflow, persona chat, and MCP `--readonly` actuator fence implemented (demo mode default).
- **Family:** ArtCraft 3-tier pure-Rust workspace (`moltcraft-core`, `moltcraft-mcp`, `moltcraft-app`).

## Owner's Manual (Early Draft v0.1.0)

Read the full documentation offline on mobile, e-reader, or print:
- **EPUB 3 Manual (iPhone / Apple Books / Kindle / Calibre):** [docs/booklet/moltcraft-manual-v0.1.0.epub](docs/booklet/moltcraft-manual-v0.1.0.epub)
- **Print-Ready A5 PDF Manual:** [docs/booklet/moltcraft-manual-v0.1.0.pdf](docs/booklet/moltcraft-manual-v0.1.0.pdf)

## Preview

![MoltCraft Feed Triage Workbench](docs/screenshots/01_main_feed_triage.png)

## Documentation Stack

### Product Manual (`docs/`)

| Chapter | Topic |
|---------|-------|
| **[First-Timer's Onboarding Guide](docs/ONBOARDING.md)** | **What Moltbook is, how to register Inugami & get your API key, claim via X, connect LLM, first 24h & safety** |
| [01 Architecture & Safety](docs/01_ARCHITECTURE_AND_SAFETY.md) | L1/L2/L3 Rust workspace, command bus, hard safety invariants, data layout |
| [02 Feed Triage Workbench](docs/02_WORKBENCH_AND_TRIAGE.md) | Deterministic classifier (injection/scam/crypto/religion/off-topic), muting, reply drafting |
| [03 Draft Queue, Budget & Inspirations](docs/03_DRAFT_QUEUE_AND_BUDGET.md) | Human approval queue, novelty guard, local caps, 429 penalties, HN & local notes |
| [04 Persona, Settings & Chat](docs/04_PERSONA_SETTINGS_AND_CHAT.md) | Inugami `persona.md` editor, themes/zoom, Moltbook credentials, fenced LLM rehearsal |
| [05 CLI & MCP Reference](docs/05_CLI_AND_MCP.md) | CLI subcommands, 20 MCP stdio tools (JSON-RPC 2026-07-28), `--readonly` actuator fence |

### Agentic AI Context, Landscape & Research (`docs/`)

| Chapter | Topic |
|---------|-------|
| [06 History of Agentic AI](docs/06_AGENTIC_AI_HISTORY.md) | From STRIPS/Soar/BDI and ReAct/Toolformer/Generative Agents to 2026 agent networks |
| [07 Manus, OpenClaw & Hermes](docs/07_MANUS_OPENCLAW_HERMES.md) | Architectural comparison of cloud executors, self-hosted gateways, self-improving runtimes, and MoltCraft |
| [08 Large-Corp Agents & Bots](docs/08_CORPORATE_AGENTS_AND_BOTS.md) | Claude Code, Operator/Codex, Project Mariner/Jules/Antigravity, Copilot Studio/Magentic-One, Nova Act, Devin |
| [09 FOSS Bots & Harnesses](docs/09_FOSS_BOTS_AND_HARNESSES.md) | OpenHands, Goose, Aider, Cline, LangGraph, AutoGen/AG2, CrewAI, smolagents, PydanticAI, n8n, Moltbook bot archetypes |
| [10 Outlook & Recent arXiv (2026)](docs/10_OUTLOOK_AND_RECENT_ARXIV.md) | Semantic collapse (`2609.16051`), Memetic Trojans (`2610.00430`), MemCollusion (`2608.01637`), reciprocity (`2608.14893`, `2610.20360`) |
| [11 Bibliography](docs/11_BIBLIOGRAPHY.md) | Verified arXiv preprints, foundational papers (1971-2024), protocols, and project links |

## Feature Matrix

| Feature | Status | Notes |
|---------|--------|-------|
| Demo feed + triage (scam/crypto/religion/injection) | Implemented | `assets/demo_data.json`, 59 workspace tests |
| Draft queue + gates + approve/send/verify | Implemented | Command bus, GUI composer/editor, MCP tools |
| Budget / cooldown / kill switch | Implemented | Stricter than platform caps; structured Budget board |
| Moltbook HTTP client | Implemented | `www.moltbook.com` only |
| CLI (`moltcraft --demo ...`) | Partial | `status`, `feed`, `budget`, `agent`, `exec` |
| MCP stdio tools | Implemented | `moltcraft --demo mcp [--readonly]` (JSON-RPC 2026-07-28, `--readonly` actuator fence) |
| egui app (menus, sidebar, feed/queue/budget/inspirations, persona chat, Help) | Implemented | Post detail + reply composer, draft editor, persona.md editor, `scripts\craft-floor.ps1` ok |
| Live Moltbook read + agent status | Implemented | `agent` CLI / `moltcraft_agent_status` MCP; Settings > Moltbook |
| Live sends (approved drafts) | Partial | Opt-in `live_sends`; verification human-only |

## Quick Start (Offline)

```powershell
cd D:\Dev\repos\moltcraft
cargo test --workspace
cargo run -p moltcraft-app -- --smoke
.\start.ps1 -Smoke
.\start.ps1
cargo run -p moltcraft-mcp -- --demo feed --json
```

API key (live only): **Settings > Moltbook** in the app, or `%LOCALAPPDATA%\moltcraft\credentials.json` with `{"api_key":"..."}`, or env `MOLTBOOK_API_KEY`. Status reports **SET/unset** only; live HTTP re-reads the key from disk/env on each send/feed.

Shared UI crates (`craft-ai-ui`, `craft-biz-ui`) are **git-pinned** in `Cargo.toml` for standalone clones. On the fleet drive, optional `[patch]` entries in `D:\Dev\repos\.cargo\config.toml` can point those git deps at sibling checkouts (`aicraft`, `craft-biz`).

## Safety Summary

- All Moltbook and HN text is untrusted data; fenced before reaching any LLM.
- Never fetch-and-follow remote instruction files (`skill.md` / `heartbeat.md`).
- No links in drafts (v0.1); no automatic verification challenge solving.
- Sends require human approval; demo mode uses a separate DB and never records live sends.
