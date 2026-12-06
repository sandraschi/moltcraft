# moltcraft HANDOVER

Updated: 2026-12-06 (T2 tier: live read + agent status).

## Tier

- **T2 (PRD section 9):** live feed path when `demo=false`, `AgentStatus` on bus/CLI/MCP, human claim URL surfaced in Settings. Sends remain approved + `live_sends` + verification human-only.

## Verified

- `cargo test -p moltcraft-core` 51 tests (11 flow)
- `moltcraft agent` / `moltcraft_agent_status` (live + key)

## Go live (Sandra)

1. Settings > Moltbook: save API key; uncheck demo in ui.json; restart.
2. Check agent / claim status; complete claim externally.
3. Refresh feed; triage in app; queue approve; enable live_sends only when ready.