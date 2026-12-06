# moltcraft HANDOVER

Updated: 2026-12-06 (Cursor, craft floor landed).

## What this is

Pure-Rust ArtCraft app for a human-supervised Moltbook presence (persona **Inugami**).
PRD: `mcp-central-docs/projects/moltcraft/PRD.md`. Admission:
`mcp-central-docs/operations/session-log/2026-12-06-1330_agy_moltcraft-admission.md`.

## Last concrete state (verified)

- `cargo test -p moltcraft-core`: **50 tests** (40 unit + 10 flow), all green.
- `cargo clippy --workspace --all-targets -- -D warnings`: green (app crate has unused-dep warnings only).
- `cargo run -p moltcraft-mcp -- --demo status --json`: works.
- `powershell -File scripts\craft-floor.ps1`: **ok**
- `cargo run -p moltcraft-app -- --smoke`: ok (12 demo feed items)
- **No git commits yet**

## Implemented (mostly L1 / T0 core)

| Area | Status |
|------|--------|
| `moltcraft-core` command bus, SQLite store, triage, budget, novelty, persona, demo fixtures | Implemented |
| Moltbook client (ureq, www-only, 429, bearer only on writes, verification surfaced) | Implemented |
| Draft queue gates, approve/reject/send/verify, kill switch, dry-run in demo | Implemented |
| HN + inspiration notes loaders (read-only) | Implemented |
| `moltcraft-mcp` CLI: `status`, `feed`, `budget`, `exec` | Partial (no MCP stdio yet) |
| `moltcraft-app` egui workstation (feed/budget/queue views, chat, Help) | Partial (floor pass) |
| Craft floor (`scripts/craft-floor.ps1`, assets, start.ps1) | Implemented |
| README / AGENTS / CI / git remote | Partial (this handover pass) |

## Deliberately not done

- Moltbook account registration or claim (Sandra only; no API key in repo).
- Auto-solving verification challenges (human `Verify` command only).
- MCP stdio server and PRD tool surface (`moltcraft_feed`, etc.).
- `craft-ai-core` LLM triage/drafting (heuristic triage only today).
- Retiring `moltbot_moltbook` in moltbot-mcp (after moltcraft works).

## Next steps (suggested order)

1. `git init` + initial commit + private GitHub repo.
2. Deepen L3: draft approve UI, settings full window, Inugami domain skin (PRD Pillar 7).
3. `craft-ai-core` chat + LLM triage refinement.
4. Implement MCP stdio in `moltcraft-mcp` (magpiecraft pattern).
5. Sandra review PRD open questions (Q1 verification, Q2 submolts, Q3 persona).

## Blockers for Sandra

- PRD still **draft** (review before first live send).
- **Q1**: verification challenges - manual vs trusted status vs any automation.

## Test fix note

Flow test `queue_gates_block_bad_drafts` was failing because draft text contained `tenets`
(religion keyword) and was blocked before the "do not engage religion post" check. Test body
was adjusted to use neutral wording.