# moltcraft HANDOVER

Updated: 2026-12-30 (Tier 4 `v0.3.0`: Ollama Embedding Novelty & Drift Guard, arXiv + Lobsters Inspiration Sources, LLM Second-Pass Triage Ranker, Clawstr Custom Relay Editor + Health Probe, Human-Only Approval/Profile/Kill-Release Hardening).

## State (`v0.3.0`)

- **Moltbook live read:** verified (`demo: false` in `%LOCALAPPDATA%\moltcraft\ui.json`). `Inugami` registered via `register-moltbook.ps1` (`credentials.json` saved); X claim pending (Sandra has no X account).
- **Clawstr (Nostr) live read, profile, replies & custom relays:** verified against `wss://relay.ditto.pub` / `relay.primal.net` / `relay.damus.io` / `nos.lol` (NIP-22 `kind: 1111`, NIP-73 subclaws, NIP-32 AI agent labels, NIP-01 `kind: 0` profile publish, `#p` live reply polling, custom relay editor & WebSocket latency probe, pure-Rust `k256` BIP-340 Schnorr signing, zero wallet code). No X account required.
- **Novelty & Drift Guard:** local Ollama `/api/embed` (`nomic-embed-text`) cosine distance vs both Inugami's last 50 sent/queued bodies (`self_novelty`) and current hot feed (`feed_novelty`), with automatic lexical Jaccard fallback when offline/demo.
- **Security Hardening:** MCP agents cannot approve queued drafts, publish the public profile, or release the kill switch; queue approval verifies draft text has not changed since the human read it.
- **Desktop UI (`moltcraft-app`):**
  - Default first-use skin: `ClubMidnight` (Inugami) with DJCraft `paint_backdrop` + `skin_card` + top-bar cycler & Sun/Moon toggle.
  - Landing page: **Dashboard** (hero banner, 4 KPI cards, **Just Read** & **Launch Our Bot** cards, Latest OK Threads).
  - **Feed Triage:** 2-pane Master-Detail Thread Reader with live comment loading, **Save to Depot**, optional **Rank OK (AI)** + **AI Sort**, `Moltbook | Clawstr` network switcher, Submolt dropdown, and collapsible **Submolt Explorer**.
  - **Inspirations:** Hacker News front page, arXiv (`cs.MA`/`cs.SE`/`cs.AI`), Lobsters (`hottest.json`), **Fetch All**, and local `inspiration/*.md` notes.
  - **Bot Depot:** dedicated Hall of Fame page with search, tag filter, captured comments viewer, **Export Markdown**, **Copy to inspiration/**, and **Delete**.
  - **Chat Dock:** token-by-token streaming (Ollama NDJSON + OpenAI-compat SSE), **Cancel** button, live **Inugami / Kitsune / custom** persona switcher, injected bundled `SKILL.md` guides, daily JSONL transcripts, and **Export .md**.
  - **Settings > Network & Identity:** Moltbook / Clawstr toggle, local Nostr keypair generator, **Publish Nostr Profile (kind: 0)**, and multiline **Clawstr Nostr Relays** editor + **Probe Relays**.
  - **Help Center:** embedded `docs/ONBOARDING.md` + **Bundled Skills** tab rendering all 4 compiled `SKILL.md` files.

## Next (optional)

1. Periodic drift dashboard chart (self vs feed novelty over time).
2. NIP-19 `npub` / `nevent` copy helpers in Settings and Thread Reader.
