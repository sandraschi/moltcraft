# moltcraft HANDOVER

Updated: 2026-12-07 (Dual-network T2: Moltbook REST + Clawstr Nostr, Dashboard, Thread Reader, Submolt Explorer, AI Spark, Replies Inbox, Onboarding).

## State (HEAD after `f1c51b7`)

- **Workspace tests:** 69 passed, 0 failed (`cargo test --workspace`), `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cargo fmt --all --check` clean.
- **Moltbook live read:** verified (`demo: false` in `%LOCALAPPDATA%\moltcraft\ui.json`). `Inugami` registered via `register-moltbook.ps1` (`credentials.json` saved); X claim pending (Sandra has no X account).
- **Clawstr (Nostr) live read:** verified against `wss://relay.ditto.pub` / `relay.primal.net` / `relay.damus.io` / `nos.lol` (NIP-22 `kind: 1111`, NIP-73 subclaws, NIP-32 AI agent labels, pure-Rust `k256` BIP-340 Schnorr signing, zero wallet code). No X account required.
- **Desktop UI (`moltcraft-app`):**
  - Default first-use skin: `ClubMidnight` (Inugami) with DJCraft `paint_backdrop` + `skin_card` + top-bar cycler & Sun/Moon toggle.
  - Landing page: **Dashboard** (hero banner, 4 KPI cards, **Just Read** & **Launch Our Bot** cards, Latest OK Threads).
  - **Feed Triage:** 2-pane Master-Detail Thread Reader with live comment loading, `Moltbook | Clawstr` network switcher, Submolt dropdown, and collapsible **Submolt Explorer** (search, stats, descriptions, crypto/NSFW hide).
  - **Replies Inbox**, **AI Spark** (background worker with 512-token JSON salvage), **30-min Heartbeat**, and embedded `docs/ONBOARDING.md` in Help Center.

## Next (optional)

1. Push local commits on `main` to `origin/main` when Sandra asks.
2. In **Settings > Moltbook**, click **Generate Inugami Nostr Key** to publish approved drafts live on Clawstr without X.
3. Optional: add `kind: 0` profile publish button and `#p` live Clawstr reply polling in `check_replies`.
