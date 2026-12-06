# moltcraft HANDOVER

Updated: 2026-12-06 (Cursor, GUI queue + Moltbook settings).

## Last verified

- `cargo clippy -p moltcraft-app -D warnings` green
- `cargo test -p moltcraft-core` / `moltcraft-mcp` green
- `craft-floor.ps1` ok

## New in app (this pass)

- **Queue page:** Approve / Reject / Send (dry-run or live) + per-row verification UI.
- **Settings > Moltbook:** Status, `live_sends` toggle (`SetLive`), demo-on-next-launch flag (ui.json), human verification panel.

## Still open

- Git-pin shared UI crates for standalone clones.
- In-app API key editor (still file/env only).
- Sandra: PRD Q1, persona sign-off.