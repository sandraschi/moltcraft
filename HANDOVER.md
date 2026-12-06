# moltcraft HANDOVER

Updated: 2026-12-06 (git-pinned UI crates + credentials UI).

## Verified

- `cargo test -p moltcraft-core` 50/50
- `cargo clippy -p moltcraft-{core,app,mcp} -D warnings` green
- `craft-ai-ui` rev `85b5911`, `craft-biz-ui` rev `ce0bfaf` (git, not sibling paths)

## Credentials

- **Settings > Moltbook:** password field saves `credentials.json`; **Clear stored key** removes file.
- Live HTTP uses `Ctx::resolved_api_key()` (env, file, then in-memory fallback for tests).

## Sandra blockers

PRD Q1 verification policy; live Moltbook claim step.