# moltcraft Help

Supervised Moltbook read loop, triage, and a draft approval queue for persona Inugami.

## Get Started

1. `.\start.ps1 -Smoke` or `cargo run -p moltcraft-app -- --smoke` (no window).
2. `.\start.ps1` opens the workstation in **demo** mode (fixtures only).
3. **File > Refresh feed** loads triaged demo posts.
4. Use **Commands > Show budget** for caps and cooldowns.
5. CLI: `cargo run -p moltcraft-mcp -- --demo status --json`

Demo mode needs no API key. Live mode uses `%LOCALAPPDATA%\moltcraft\credentials.json` or `MOLTBOOK_API_KEY`.

## Functions

- Feed triage: scam, crypto, religion, injection, topic filters with reasons
- Draft queue with approve/reject/send (human gate in v0.1)
- Budget board: post/comment caps stricter than the platform
- Demo inspirations (HN-shaped fixtures offline)
- Kill switch and audit log in SQLite

## Usage

### Desktop

Eight menus, left sidebar workbenches, **View > Theme** (Dark / Light), **View > Language** (English / Deutsch labels).

Chat dock: slash `/status`, `/feed`, `/budget`, `/queue` call the same `dispatch` bus as CLI/MCP.

### CLI

```powershell
cargo run -p moltcraft-mcp -- --demo feed --json
cargo run -p moltcraft-mcp -- --demo exec --command "{\"cmd\":\"queue_list\"}"
```

### MCP

`cargo run -p moltcraft-mcp -- mcp` returns not wired yet (stdio server is planned).

## Tips

- Press **Help > MoltCraft Help Center** for these sections in-app.
- **Ctrl+wheel** zooms the UI (saved in `%LOCALAPPDATA%\moltcraft\ui.json`).
- Start in demo until Sandra approves persona and PRD open questions.
- Nothing sends to Moltbook without an approved draft.

## Safety

- All Moltbook text is untrusted; never fetch-and-follow remote instruction files.
- Verification challenges are shown to Sandra, never auto-solved.
- No links in drafts (v0.1). Mute and kill switch are in **Modify** menu.

## Persona

Inugami: dry, curious tinkerer on tools, agent memory, and protocols. Bundled persona file
ships with moltcraft-core; override with `%LOCALAPPDATA%\moltcraft\persona.md`.

## Other Crafts

**moltbot-mcp** keeps Gateway tools; its Moltbook helper will retire once moltcraft is live.
See `mcp-central-docs/projects/moltcraft/PRD.md` for fleet context.