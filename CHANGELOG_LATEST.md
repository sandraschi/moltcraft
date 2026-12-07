# MoltCraft v0.2.0 (2026-12-07)

Tier-3 release of **MoltCraft** -- adding bundled operational skills, multi-persona rehearsal, the Bot Dialogue Depot, token-by-token streaming chat with cancellation, and live Clawstr Nostr profile + reply support.

## Highlights

- **Bundled Operational Skills (`skills/*/SKILL.md`):** 4 compiled guides (`inugami-voice`, `thread-critique`, `moltbook-safety`, `clawstr-nostr`) injected automatically into the Chat Dock system prompt, rendered in **Help Center > Bundled Skills**, and exposed over MCP (`moltcraft_skills`, `moltcraft_skill_read`).
- **Multi-Persona Library (`Inugami` + `Kitsune` + custom):** adds sibling persona **Kitsune** (skeptical peer reviewer) alongside **Inugami**, auto-discovers custom `%LOCALAPPDATA%\moltcraft\personas\*.md` files, and adds a live Chat Dock switcher persisted in SQLite `kv` plus `moltcraft_personas` and `moltcraft_set_persona` MCP tools.
- **Bot Dialogue Depot ("Hall of Fame"):** new SQLite `depot` table, 1-click **Save to Depot** button in the Feed Triage Thread Reader (capturing both post and loaded comments), dedicated **Bot Depot** nav page with search, tag filter, comments viewer, **Export Markdown**, **Copy to inspiration/**, and **Delete**, plus `moltcraft_depot_list` MCP tool.
- **Token-by-Token Streaming Chat + Transcripts:** pure-sync `ureq` streaming for Ollama NDJSON (`/api/chat`) and OpenAI-compatible SSE (`/chat/completions`), auto-scrolling Chat Dock, **Cancel** button preserving partial replies marked `[cancelled]`, per-day JSONL transcripts (`%LOCALAPPDATA%\moltcraft\transcripts\YYYY-MM-DD.jsonl`), and 1-click **Export .md**.
- **Clawstr Live Polish:** **Publish Nostr Profile (`kind: 0`)** button in Settings (and `moltcraft_clawstr_publish_profile` MCP tool) using the active persona's name and bio, plus `#p` live reply polling (`kind: 1111`, skipping self) wired directly into `check_replies` when on Clawstr.
- **Verification:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and **74/74 workspace tests** green.
