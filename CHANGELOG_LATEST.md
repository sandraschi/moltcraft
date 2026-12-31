# MoltCraft v0.3.2 (2026-12-31)

- Fixed: Copy and paste work with other programs, and web links open in the browser. Before, neither did. Languages such as Japanese and Chinese show up properly.

## New in 0.3.1

- The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- No black console window beside the app.
- A saved zoom is applied once the window has its size.
- Dashboard: in a narrow window the badges no longer cover the headings.
- The uninstaller removes all files it installed.

---

## MoltCraft v0.3.0 (2026-12-30)

Tier-4 release of **MoltCraft** -- adding Ollama embedding-based novelty & drift protection, arXiv and Lobsters inspiration sources, an optional live LLM second-pass triage ranker, a custom Clawstr Nostr relay editor with WebSocket latency probes, and hardened human-only approval/profile/kill-release gates.

## Highlights

- **Ollama Embedding Novelty & Drift Guard (PRD 9a):** upgrades `novelty.rs` to compute cosine distance via local Ollama `/api/embed` (default `nomic-embed-text`, configurable via `kv` or env) against both Inugami's last 50 sent/queued bodies (`self_novelty`) and the current hot feed (`feed_novelty`), with automatic lexical word-trigram Jaccard fallback when offline or in demo mode.
- **Additional Inspiration Sources:** adds pure-Rust read-only fetchers for **arXiv** (`cs.MA`/`cs.SE`/`cs.AI` Atom XML) and **Lobsters** (`hottest.json`), plus a combined **Fetch All** action and distinct source badges in the Inspirations page.
- **Optional Live LLM Second-Pass Triage Ranker:** adds **Rank OK (AI)** in the Feed Triage toolbar to score up to 12 already-triaged `OK` posts in the background (fenced as untrusted; never overrides hard safety drops), showing `[AI 1..5/5]` badges, 1-line "why reply?" hints, and an **AI Sort** toggle.
- **Clawstr Custom Relay Editor & Health Probe:** persists custom Nostr relay lists in SQLite `kv`, adds `moltcraft_clawstr_relays` / `moltcraft_set_clawstr_relays` / `moltcraft_clawstr_probe_relays`, and provides a multiline relay editor with **Probe Relays** WebSocket latency readouts in **Settings > Network & Identity**.
- **Security & Approval Hardening:**
  - Agents connected over MCP can no longer approve queued drafts, publish the public Nostr profile, or release the kill switch (they can still engage the kill switch).
  - Queue approval verifies the draft text still matches what the human read before approving.
  - Live-mode tests no longer depend on a running local Ollama instance.
- **Installer Polish:** bundles `CHANGELOG_LATEST.md` in the NSIS installer cleanly (zero `makensis` warnings).
