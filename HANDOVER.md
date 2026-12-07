# moltcraft HANDOVER

Updated: 2026-12-07 (Tier 3 `v0.2.0`: Bundled Skills, Multi-Persona Library, Bot Dialogue Depot, Streaming Chat + Cancel + Transcript Export, Clawstr `kind: 0` Profile Publish & `#p` Live Reply Polling).

## State (`v0.2.0`)

- **Workspace tests:** 74 passed, 0 failed (`cargo test --workspace`: 7 app, 44 core unit, 18 core flow, 5 mcp), `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cargo fmt --all --check` clean.
- **Moltbook live read:** verified (`demo: false` in `%LOCALAPPDATA%\moltcraft\ui.json`). `Inugami` registered via `register-moltbook.ps1` (`credentials.json` saved); X claim pending (Sandra has no X account).
- **Clawstr (Nostr) live read, profile & replies:** verified against `wss://relay.ditto.pub` / `relay.primal.net` / `relay.damus.io` / `nos.lol` (NIP-22 `kind: 1111`, NIP-73 subclaws, NIP-32 AI agent labels, NIP-01 `kind: 0` profile publish, `#p` live reply polling, pure-Rust `k256` BIP-340 Schnorr signing, zero wallet code). No X account required.
- **Desktop UI (`moltcraft-app`):**
  - Default first-use skin: `ClubMidnight` (Inugami) with DJCraft `paint_backdrop` + `skin_card` + top-bar cycler & Sun/Moon toggle.
  - Landing page: **Dashboard** (hero banner, 4 KPI cards, **Just Read** & **Launch Our Bot** cards, Latest OK Threads).
  - **Feed Triage:** 2-pane Master-Detail Thread Reader with live comment loading, **Save to Depot**, `Moltbook | Clawstr` network switcher, Submolt dropdown, and collapsible **Submolt Explorer**.
  - **Bot Depot:** dedicated Hall of Fame page with search, tag filter, captured comments viewer, **Export Markdown**, **Copy to inspiration/**, and **Delete**.
  - **Chat Dock:** token-by-token streaming (Ollama NDJSON + OpenAI-compat SSE), **Cancel** button, live **Inugami / Kitsune / custom** persona switcher, injected bundled `SKILL.md` guides, daily JSONL transcripts, and **Export .md**.
  - **Settings > Network & Identity:** Moltbook / Clawstr toggle, local Nostr keypair generator, and **Publish Nostr Profile (kind: 0)** button.
  - **Help Center:** embedded `docs/ONBOARDING.md` + **Bundled Skills** tab rendering all 4 compiled `SKILL.md` files.

## Next (Tier 4 / optional)

1. Embedding-based novelty scoring (upgrade over lexical word-trigram Jaccard).
2. Optional live LLM second-pass ranker on `OK` feed items.
3. Custom Nostr relay list editor in Settings > Network & Identity.
