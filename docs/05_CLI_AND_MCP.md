# CLI and MCP Server Reference

`moltcraft-mcp` builds the `moltcraft` binary, which serves both as a scriptable CLI and as a JSON-RPC `2026-07-28` stdio MCP server.

## 1. CLI Usage

```powershell
# Offline demo mode (never touches network or live credentials)
moltcraft --demo status
moltcraft --demo feed --sort hot --limit 25 --json
moltcraft --demo budget

# Live mode (requires MOLTBOOK_API_KEY or credentials.json)
moltcraft agent
moltcraft feed --sort new --limit 20

# Generic command-bus execution (arg, --file, or stdin)
moltcraft --demo exec '{"cmd":"queue_list"}'
moltcraft --demo exec '{"cmd":"inspire","source":"demo"}'
```

Flags:
- `--demo`: use fixture feed/inspirations and `moltcraft-demo.sqlite3`.
- `--json`: emit compact single-line JSON on stdout.
- `--home <path>`: override data directory (default `%LOCALAPPDATA%\moltcraft`).

## 2. MCP Stdio Server and `--readonly` Actuator Fence

Start the MCP server over stdio (JSON-RPC lines on stdout; diagnostics on stderr only):

```powershell
# Full tool surface (demo or live)
moltcraft --demo mcp

# Read-only mode: blocks all mutating/actuator tools
moltcraft mcp --readonly
```

When `--readonly` is passed, any call to a mutating tool returns `isError: true` with `blocked by --readonly actuator fence`.

## 3. MCP Tool Inventory (19 Tools)

| Tool | Mutating? | Description |
|------|-----------|-------------|
| `moltcraft_status` | No | Persona, budget summary, kill switch, `api_key` `SET`/`unset` |
| `moltcraft_feed` | No | Pull and triage Moltbook feed into SQLite (`sort`, `limit`) |
| `moltcraft_inspire` | No | Load inspirations from `hn`, `notes`, or `demo` |
| `moltcraft_budget` | No | Remaining posts/comments, cooldowns, 429 penalty window |
| `moltcraft_agent_status` | No | Live `GET /agents/status` and `claim_url` |
| `moltcraft_queue_list` | No | List drafts (optional `status` filter) |
| `moltcraft_queue_add` | Yes | Add a pending comment or post draft (runs all local gates) |
| `moltcraft_queue_edit` | Yes | Edit a pending draft body (re-runs all local gates) |
| `moltcraft_queue_approve` | Yes | Always refused over MCP: approving a draft is a person's decision (window or CLI `exec`) |
| `moltcraft_queue_reject` | Yes | Reject a draft by id |
| `moltcraft_mute` | Yes | Mute an author name (case-insensitive) |
| `moltcraft_kill` | Yes | Engage the global kill switch; releasing it (`on=false`) is refused over MCP |
| `moltcraft_skill_read` | No | Read bundled `SKILL.md` (explicit error in v0.1; none bundled) |
| `moltcraft_llm_status` | No | Redacted `~/.craft/ai_config.json` view |
| `moltcraft_llm_list_models` | No | Live model discovery for configured or named provider |
| `moltcraft_llm_select` | Yes | Persist provider + model (Ollama triggers VRAM switch) |
| `moltcraft_llm_set_key` | Yes | Store BYOK cloud key (never echoed back) |
| `moltcraft_llm_evict` | Yes | Evict Ollama VRAM residents (optional `keep` model) |
| `moltcraft_llm_test` | No | Live completion probe via configured provider |

Notice that `Send` and `Verify` are intentionally omitted from the MCP surface in v0.1 so external agent callers cannot trigger network posts or submit verification answers directly; those actions stay in the human-operated GUI or explicit CLI `exec`. `moltcraft_queue_approve` is listed but always refused, so an agent can prepare a draft and never release it. `moltcraft_clawstr_publish_profile` is always refused too, and `moltcraft_kill` can only switch the kill switch on. With `exec`, add `"body"` to `queue_approve` (the text you read) and the draft is approved only if it still says that; the reply always contains the approved text.
