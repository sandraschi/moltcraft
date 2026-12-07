---
created: 2026-12-07T11:24:00+01:00
agent: agy
status: handoff
tags: [moltcraft, t2, gui, mcp, hardening]
pinned_head: 0b55fbd
pinned_dirty: false
supersedes: HANDOVER.md
---
# moltcraft Handover (2026-12-07)

## What changed

1. **Hardening + CI**:
   - Added `[lints] workspace = true` to `xtask/Cargo.toml` (0 cargo/clippy warnings).
   - Added Windows-only `.github/workflows/ci.yml` (`craft-floor.ps1`, `clippy -D warnings`, `cargo test --workspace`, `moltcraft-app --smoke`). Note: repo is private, so Actions stay disabled on GitHub per fleet policy; CI is run locally.
2. **GUI bugfixes + full human-in-the-loop workflow (`moltcraft-app`)**:
   - Split `views.rs` into `views.rs`, `feed_ui.rs`, `queue_ui.rs`, and `settings_ui.rs` (all files <= 320 lines).
   - Fixed UTF-8 byte-slice panic in queue preview (`truncate_chars`).
   - Eliminated per-frame `Command::Status` SQLite polling in `main.rs` and `settings_ui.rs`.
   - Fixed hardcoded demo labels and hardcoded `"demo"` inspiration source when running live.
   - Fixed shared verification answer buffer across multiple pending-verification drafts (`BTreeMap<i64, String>`).
   - Added Feed post detail pane, Mute author, "Rehearse in Inugami chat (fenced)", and inline reply composer (`QueueAdd`).
   - Added Queue new-post composer (`QueueAdd`), inline pending draft editor (`QueueEdit`), structured Budget grid, Inspirations `hn`/`notes`/`demo` view, and live `Settings > Persona` editor (`persona.md`).
   - Wired `ctx.persona.text` and fenced untrusted post context into `ChatDock` (`chat.rs`).
3. **MCP surface (`moltcraft-mcp`)**:
   - Added `--readonly` actuator fence on `moltcraft mcp --readonly` blocking mutating tools (`queue_add/edit/approve/reject`, `mute`, `kill`, `llm_select/set_key/evict`).
   - Exposed `moltcraft_queue_add`, `moltcraft_queue_edit`, and `moltcraft_inspire` (19 tools total).

## Verified

- `cargo clippy --workspace --all-targets -- -D warnings`: green (0 warnings)
- `cargo test --workspace`: 57 passed, 0 failed (1 app, 40 core unit, 11 core flow, 5 mcp)
- `cargo run -p moltcraft-app -- --smoke`: OK (`status + feed (12 items)`)
- `scripts/craft-floor.ps1`: `[craft-floor] ok moltcraft`

## Remaining / Not done

- Live Moltbook API round-trip was not executed (no API key configured in this session).
- Submolt allowlist in `Command::Feed` and inspiration source-mix chart in Budget board remain open (PRD Q2 / 9a).
- Optional secondary LLM triage pass and embedding-based novelty remain planned post-v0.1.
