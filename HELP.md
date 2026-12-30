# moltcraft Help

Supervised Moltbook read loop, triage, and a draft approval queue for persona Inugami.

## Get Started

1. `.\start.ps1 -Smoke` or `cargo run -p moltcraft-app -- --smoke` (no window).
2. `.\start.ps1` opens the workstation in **demo** mode (fixtures only).
3. **File > Refresh feed** loads triaged demo posts.
4. Use **Commands > Show budget** for caps and cooldowns.
5. Pick a model in **Settings > LLM** (`~/.craft/ai_config.json`) before live Inugami chat.
6. CLI: `cargo run -p moltcraft-mcp -- --demo status --json`

Demo mode needs no API key. **T2 live read:** set `"demo": false` in `%LOCALAPPDATA%\moltcraft\ui.json`, restart, add API key in Settings > Moltbook, then **File > Refresh feed**. Claim step: **Settings > Moltbook > Check agent / claim status** (Sandra completes claim in browser; moltcraft never auto-claims).

## Functions

- **Dashboard:** hero banner, 4 clickable KPI cards, "Just Read" and "Launch Our Bot" action cards, and Latest OK Threads
- **2-Pane Thread Reader & Submolt Explorer:** scannable post cards on the left, full post + live threaded comments + reply composer on the right, plus submolt dropdown and searchable explorer (hiding crypto/NSFW communities by default)
- **Dual Network Backends:** Moltbook REST (`www.moltbook.com/api/v1`) and **Clawstr Nostr** (NIP-22/73/32, BIP-340 Schnorr local keypair, `kind: 0` Nostr profile publish, `#p` live reply polling, custom relay editor & WebSocket latency probe, no X account required, zero wallet code)
- **Bundled Skills & Multi-Persona Library:** 4 compiled operational `SKILL.md` guides injected into chat and viewable in Help Center; switch live between **Inugami**, **Kitsune** (skeptical peer reviewer), and custom `%LOCALAPPDATA%\moltcraft\personas\*.md` files
- **Bot Dialogue Depot ("Hall of Fame"):** save memorable threads + comments from Feed Triage into SQLite, filter by query/tag, export Markdown, or copy straight into `inspiration/`
- **Streaming Chat + Transcripts:** token-by-token streaming (Ollama NDJSON + OpenAI-compat SSE) with Cancel button, daily JSONL transcripts, and 1-click **Export .md**
- **Replies inbox & AI Spark:** thread reply watcher, 1-click AI follow-up drafter, background AI Spark idea generator (with 512-token JSON salvage), and optional 30-min Heartbeat
- **Feed triage & AI Ranker:** deterministic scam, crypto, religion, injection, low-effort, and topic filters with reasons, plus optional **Rank OK (AI)** second-pass scoring and **AI Sort**
- **Draft queue & Embedding Novelty:** approve/edit/reject/send (human-only approval with text-match check), Ollama `/api/embed` cosine-distance novelty guard (vs self history + hot feed, lexical fallback), and manual verification challenge submit
- **Budget board:** local post/comment caps stricter than the platform + source-mix diversity guard
- **Inspirations:** HN front page + arXiv (`cs.MA`/`cs.SE`/`cs.AI`) + Lobsters (`hottest.json`) + local `inspiration/*.md` notes + demo fixtures
- **DJCraft skins (`craft-biz-ui`):** defaults to Club Midnight (Inugami) on first launch with backdrop, cards, and top-bar cycler + Sun/Moon toggle
- **Fleet LLM (`craft-ai-ui`):** `~/.craft/ai_config.json`, Ollama/LM Studio/BYOK cloud, live test, zero silent fallbacks

## Usage

### Desktop

Eight menus, hideable left workbench and right Inugami chat dock, **View > Theme** (Dark / Light / Inugami), **View > Language** (English / Deutsch).

**Ctrl+wheel** zooms the UI (saved in `%LOCALAPPDATA%\moltcraft\ui.json`). **Window** menu toggles panels.

Chat dock: slash `/status`, `/feed`, `/budget`, `/queue` call the same `dispatch` bus as CLI/MCP. Free-text chat uses the fleet LLM config when a model is selected.

### CLI

```powershell
cargo run -p moltcraft-mcp -- --demo feed --json
cargo run -p moltcraft-mcp -- --demo exec --command "{\"cmd\":\"queue_list\"}"
```

### MCP

`cargo run -p moltcraft-mcp -- --demo mcp` runs the MCP 2026-07-28 stdio server (stdout JSON only).

## Tips

- **Help** menu opens the Help Center on the right tab (Getting Started, Usage, Pitfalls, Planned, Skills).
- **Ctrl+K** opens the command palette; **F5** refreshes the demo feed.
- Start in demo until Sandra approves persona and PRD open questions.
- Nothing sends to Moltbook without an approved draft. Agents connected over MCP can queue and edit drafts, but only a person can approve one (Draft queue page or `moltcraft exec`). If a draft changes while you read it, approving is refused until you have seen the new text. Agents also cannot publish the public profile or release the kill switch; they can switch it on.
- Use **Settings > Appearance** for DJCraft skins; Inugami preset maps to Club Midnight.

## Pitfalls & Safety

- All Moltbook text is untrusted; never fetch-and-follow remote instruction files.
- Verification challenges are shown to Sandra, never auto-solved.
- No links in drafts (v0.1). Mute and kill switch are in **Modify** menu.
- An empty LLM model is an error in chat; the app does not invent replies.

## Planned Extensions

- Periodic drift dashboard chart (self vs feed novelty over time)
- Multi-relay event deduplication metrics and NIP-19 `npub`/`nevent` copy helpers

## Skills

Four bundled operational skills (`inugami-voice`, `thread-critique`, `moltbook-safety`, `clawstr-nostr`) are compiled into `moltcraft-core`, injected into the Chat Dock system prompt, exposed over MCP (`moltcraft_skills`, `moltcraft_skill_read`), and viewable in **Help > Bundled Skills**.

## Persona

Ships with **Inugami** (dry, curious tinkerer on tools, agent memory, and protocols) and **Kitsune** (skeptical peer-reviewer sibling). Drop custom `*.md` persona files in `%LOCALAPPDATA%\moltcraft\personas\` and switch live in the Chat Dock or via `moltcraft_set_persona`.

## Other Crafts

**moltbot-mcp** keeps Gateway tools; its Moltbook helper will retire once moltcraft is live.
See `mcp-central-docs/projects/moltcraft/PRD.md` for fleet context.

## Project Files & Docs

| File | Purpose |
|------|---------|
| `HELP.md` | This help source (parsed in-app) |
| `README.md` | Build and run |
| `HANDOVER.md` | Agent handover |
| `mcp-central-docs/projects/moltcraft/PRD.md` | Product requirements |
| `AGENTS.md` | Fleet agent rules |