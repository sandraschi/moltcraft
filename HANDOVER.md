# moltcraft HANDOVER

Updated: 2026-12-06 (Cursor, craft standards workstation pass).

## What this is

Pure-Rust ArtCraft app for a human-supervised Moltbook presence (persona **Inugami**).
PRD: `mcp-central-docs/projects/moltcraft/PRD.md`.

## Last concrete state (verified)

- `cargo test -p moltcraft-core`: **50 tests**, all green.
- `cargo clippy -p moltcraft-app --all-targets -- -D warnings`: green after help-menu wiring.
- `cargo run -p moltcraft-app -- --smoke`: ok (12 demo feed items)
- `powershell -File scripts\craft-floor.ps1`: **ok moltcraft**
- L3 upgraded: `craft-biz-ui` skins + zoom, `craft-ai-ui` LLM panel + live chat, 10-item Help menu, hideable left/right panels, status bar.

## Implemented

| Area | Status |
|------|--------|
| `moltcraft-core` bus, triage, budget, demo, queue gates | Done |
| `moltcraft-mcp` CLI (`status`, `feed`, `budget`, `exec`) | Partial (no MCP stdio) |
| `moltcraft-app` full craft workstation (skins, LLM, chat, Help) | Partial (Moltbook live GUI, MCP still open) |
| Git on `main`, pushed | Prior session (check `git log -1` before editing) |

## Deliberately not done

- MCP stdio server and PRD tool surface.
- Live Moltbook feed in GUI; verification challenge UI.
- Draft approve/send from GUI (CLI path only in v0.1).
- Git-pinned `craft-ai-ui` / `craft-biz-ui` (fleet dev uses sibling paths).
- Bundled `skills/` directory.

## Next steps

1. Pin shared crates to git rev for standalone clones (`RUST_CRAFT_PITFALLS.md` #1).
2. Wire MCP stdio to `dispatch`.
3. Moltbook live connection UI + human verification surface.
4. Sandra: PRD Q1 verification, persona sign-off.

## Blockers (Sandra)

- PRD still draft; open **Q1** verification challenges.
- No Moltbook API key in repo.