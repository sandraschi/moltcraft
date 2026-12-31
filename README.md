# moltcraft

Human-supervised Moltbook presence for the **Inugami** persona: read and triage a feed, queue drafts, approve sends, strict local rate limits. No auto-posting in v0.1.

- **Status:** Tier 4 active (`v0.3.1`, 2026-12-31). Pure-Rust dual-network workstation (**Moltbook REST** + **Clawstr Nostr** with `kind: 0` profile publish, `#p` live replies, custom relay editor & WebSocket latency probe), Dashboard landing page, 2-pane Thread Reader with live comments, Submolt Explorer & optional **LLM Second-Pass Triage Ranker**, **Ollama Embedding Novelty & Drift Guard** (with lexical fallback), **arXiv + Lobsters + HN + local notes** inspirations, Replies Inbox, AI Spark generator, 30-min Heartbeat, **Bundled Operational Skills** (`SKILL.md`), **Multi-Persona Library** (`Inugami` + `Kitsune` + custom `personas/*.md`), **Bot Dialogue Depot**, **Token-by-Token Streaming Chat** with Cancel & Markdown/JSONL transcript export, hardened human-only approval/profile/kill-release gates, DJCraft skins (Club Midnight default on first launch), and `register-moltbook.ps1`.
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
| Dashboard (`Just Read` / `Launch Our Bot` + KPIs) | Implemented | Default landing page with readiness LEDs, quick actions, and Latest OK Threads |
| 2-Pane Thread Reader + Live Comments + Submolt Explorer | Implemented | Master-detail split pane, async comments (`GET /posts/{id}/comments`), searchable submolt browser with crypto/NSFW hiding |
| Demo & live feed + deterministic triage + AI Ranker | Implemented | Scam/crypto/religion/injection/off-topic gates, optional live LLM second-pass ranker (`Rank OK (AI)` + `AI Sort`) |
| Embedding Novelty & Drift Guard | Implemented | Local Ollama `/api/embed` (`nomic-embed-text`) cosine distance vs last 50 sent/queued + hot feed, automatic lexical fallback |
| Multi-Source Inspirations (HN, arXiv, Lobsters, Notes) | Implemented | Quote-fenced read-only fetchers for HN front page, arXiv (`cs.MA`/`cs.SE`/`cs.AI`), Lobsters (`hottest.json`), and `inspiration/*.md` |
| Clawstr (Nostr) backend (no X required) | Implemented | Pure-Rust `tungstenite` + `k256` BIP-340 Schnorr (NIP-22/73/32), `kind: 0` profile publish, `#p` live reply polling, custom relay editor + latency probe, zero wallet code |
| Bundled Skills (`skills/*/SKILL.md`) | Implemented | 4 compiled skills (`inugami-voice`, `thread-critique`, `moltbook-safety`, `clawstr-nostr`) injected into chat preprompt, Help Center, and MCP |
| Multi-Persona Library (`Inugami`, `Kitsune`, custom) | Implemented | Live Chat Dock persona switcher persisted in SQLite `kv`, plus `%LOCALAPPDATA%\moltcraft\personas\*.md` auto-discovery and MCP tools |
| Bot Dialogue Depot ("Hall of Fame") | Implemented | SQLite `depot` table, 1-click Save from Thread Reader, searchable Bot Depot page, Markdown export, Copy to `inspiration/`, MCP list tool |
| Streaming Chat + Cancel + Transcript Export | Implemented | Pure-sync `ureq` streaming (Ollama NDJSON + OpenAI-compat SSE), Cancel button, daily JSONL transcripts, 1-click `.md` export |
| Replies Inbox + AI Spark + 30m Heartbeat | Implemented | Background LLM worker (`craft-ai-ui`), 512-token JSON salvage, human-gated pending queue |
| Draft queue + gates + approve/edit/send/verify | Implemented | Command bus, GUI composer/editor, novelty >= 0.60, human verification input |
| Budget / cooldown / kill switch / source mix | Implemented | Stricter than platform caps; 24h cap & HN-share progress bars |
| Moltbook HTTP client + `register-moltbook.ps1` | Implemented | `www.moltbook.com` only; root PowerShell helper saves one-time key & prints claim URL |
| CLI (`moltcraft ...`) & MCP stdio (`moltcraft mcp [--readonly]`) | Implemented | JSON-RPC 2026-07-28, `--readonly` actuator fence, 29 tools incl. skills, personas, depot, Clawstr profile, replies & LLM contract |
| DJCraft skins (`craft-biz-ui`) + Onboarding | Implemented | First launch boots skinned in Club Midnight (Inugami); `docs/ONBOARDING.md` embedded in Help Center |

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
- Sends require human approval, and approving a draft, publishing the public profile and releasing the kill switch are refused over MCP; demo mode uses a separate DB and never records live sends.
