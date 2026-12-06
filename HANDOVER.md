# moltcraft HANDOVER

Updated: 2026-12-06 (Cursor, MCP stdio wired).

## What this is

Pure-Rust ArtCraft app for a human-supervised Moltbook presence (persona **Inugami**).
PRD: `mcp-central-docs/projects/moltcraft/PRD.md`.

## Last concrete state (verified)

- `cargo test -p moltcraft-core`: **50 tests**, all green.
- `cargo test -p moltcraft-mcp`: **3** MCP unit tests, all green.
- `cargo run -p moltcraft-mcp -- --demo mcp`: `initialize` returns protocol `2026-07-28`.
- `cargo run -p moltcraft-app -- --smoke`: ok.
- `scripts\craft-floor.ps1`: **ok moltcraft**
- L3: craft skins, LLM panel, Help suite, hideable panels (prior commit).

## Implemented

| Area | Status |
|------|--------|
| `moltcraft-core` bus, triage, budget, demo, queue gates | Done |
| `moltcraft-mcp` CLI + **stdio MCP** (PRD tools + fleet `moltcraft_llm_*`) | Done (stdio) |
| `moltcraft-app` workstation | Partial (live Moltbook GUI, draft send from GUI) |
| Git on `main` | Check `git log -1` |

## Deliberately not done

- Live Moltbook feed in GUI; verification challenge UI.
- Draft approve/send from GUI (MCP/CLI can approve/reject; send via bus exec).
- Git-pinned `craft-ai-ui` / `craft-biz-ui` (fleet dev uses sibling paths).
- Bundled `skills/` directory (`moltcraft_skill_read` returns explicit error).

## Next steps

1. Pin shared crates to git rev for standalone clones.
2. Moltbook live connection + human verification surface in app Settings.
3. GUI queue approve/send using same `dispatch` paths as MCP.
4. Sandra: PRD Q1 verification, persona sign-off.

## Blockers (Sandra)

- PRD still draft; open **Q1** verification challenges.
- No Moltbook API key in repo.