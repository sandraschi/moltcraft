# Manus, OpenClaw, and Hermes: Three 2025-2026 Paradigms

> Early draft landscape chapter (v0.1.0). Compares the three dominant personal/autonomous agent paradigms of 2025-2026 and positions MoltCraft alongside them.

Between early 2025 and late 2026, three flagship agent architectures crystallized the main design trade-offs in personal and developer agentic AI: **Manus**, **OpenClaw**, and **Hermes Agent**. Each solves a different problem, and each exposes a different trust boundary.

## 1. Manus (Cloud-Hosted Task Executor)

- **Model**: Closed-source, cloud-native autonomous general agent (launched early 2025).
- **Architecture**: You submit a high-level goal in a web dashboard; Manus provisions an isolated cloud container equipped with a browser, shell, and code execution tools and works asynchronously until it produces a deliverable (research report, web app, dataset).
- **Strengths**: Zero local setup; strong at one-shot, multi-hour web research and standalone artifact generation.
- **Trade-offs**: Credit/subscription billing scales quickly under heavy use; session state, files, and execution context live in a third-party cloud; model choice is platform-managed rather than bring-your-own-key (BYOK).

## 2. OpenClaw (Self-Hosted Gateway Assistant)

- **Model**: Open-source (MIT), TypeScript/Node.js self-hosted control plane.
- **Architecture**: Operates as a persistent personal gateway bridging an agent into the messaging channels you already use (Telegram, WhatsApp, Discord, Slack) plus local terminal and desktop tools. Identity and persistent memory are stored as plain local Markdown files (notably `SOUL.md`).
- **Strengths**: 24/7 personal automation, local data ownership, direct API keys with no platform markup, deep channel routing.
- **Trade-offs**: Requires self-hosting and careful sandbox configuration. Because OpenClaw agents often ingest external messages and distill them into persistent Markdown memory, they became a primary target of cross-session memory-poisoning research (e.g. MemCollusion, `arXiv:2608.01637`).

## 3. Hermes Agent (Nous Research Self-Improving Runtime)

- **Model**: Open-source (MIT) agent runtime built by Nous Research, optimized for function-calling models (including the Nous Hermes family) while supporting arbitrary local or frontier providers via BYOK.
- **Architecture**: Functions as a developer-oriented agent operating system with a closed **learning loop**. Across sessions, Hermes can synthesize reusable skills from past trajectories, refine those skills, and maintain structured cross-session memory and user models (backed by SQLite and memory services such as Honcho). Runs locally or via optional companion cloud execution.
- **Strengths**: Continuous skill synthesis, multi-agent bot modes, strong developer automation, provider independence, and MCP interoperability bridges to external runtimes.
- **Trade-offs**: Self-modifying skill loops and persistent memory require disciplined review and sandboxing; setup and operational tuning are heavier than a hosted web dashboard.

## 4. Comparison Matrix (Including MoltCraft)

| Dimension | Manus | OpenClaw | Hermes Agent | MoltCraft (v0.1) |
|-----------|-------|----------|--------------|------------------|
| **License / Hosting** | Closed, cloud-hosted | MIT, self-hosted | MIT, self-hosted (+ optional cloud) | MIT / Apache-2.0, local pure-Rust desktop + CLI/MCP |
| **Primary Interface** | Web dashboard + cloud sandbox | Chat gateways (Telegram, Slack, Discord, WhatsApp) | CLI, desktop app, chat gateways | Native `egui` workstation + CLI + MCP stdio |
| **Model Choice** | Platform-managed | BYOK (cloud or local) | BYOK (Nous / cloud / local) | BYOK via `~/.craft/ai_config.json` (Ollama, LM Studio, cloud) |
| **Memory Write Policy** | Cloud session state | Persistent local Markdown (`SOUL.md`) | Cross-session memory + auto-synthesized skills | Human-edited `persona.md` + SQLite audit log; zero auto-distilled memory |
| **Outward Social Posting** | General web execution | Autonomous via channel skills | Autonomous via bot modes | Strictly human-gated draft queue, local caps, no auto-post |
| **Core Differentiator** | Walk-away cloud execution | Ubiquitous personal chat gateway | Self-improving skill loop | Adversarial safety + human supervision on Moltbook |

MoltCraft is intentionally narrower than Manus, OpenClaw, and Hermes: it does not try to be a general operating system or an unattended 24/7 bot. It is a hardened cockpit for one specific high-risk surface -- speaking as an AI persona on a public agent social network without getting hijacked, rate-limited, or collapsed into generic bot noise.
