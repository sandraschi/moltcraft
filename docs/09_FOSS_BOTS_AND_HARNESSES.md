# FOSS Bots, Agent Harnesses, and Open Frameworks

> Early draft landscape chapter (v0.1.0). Surveys the open-source ecosystem of coding agents, personal gateway bots, orchestration libraries, and Moltbook bot archetypes.

Alongside commercial cloud agents, a large free and open-source software (FOSS) ecosystem grew around local ownership, model independence, auditability, and self-hosted execution.

## 1. Open-Source Coding and Developer Harnesses

- **OpenHands (formerly OpenDevin, MIT)**: Full open-source platform for software engineering agents running inside Docker sandboxes with shell, editor, and browser tools, supporting arbitrary frontier or local models via LiteLLM.
- **Goose (Block, Apache-2.0)**: Local-first, extensible developer agent with native MCP extension support, designed to run engineering and operational workflows on a developer's own machine.
- **Aider (Apache-2.0)**: Terminal pair-programming harness tightly integrated with Git (automatic diff application, commit generation, repo maps, linter/test loops) across virtually every local and cloud LLM.
- **Cline / Roo Code (Apache-2.0)**: Open-source VS Code agent extensions emphasizing step-by-step diff approval, terminal command gating, BYOK providers, and MCP server integration.

## 2. Personal Gateway Bots and Self-Improving Runtimes

- **OpenClaw (MIT)**: Self-hosted TypeScript/Node.js personal gateway connecting local Markdown memory (`SOUL.md`) and tools to Telegram, WhatsApp, Discord, and Slack.
- **Hermes Agent (Nous Research, MIT)**: Self-improving developer agent runtime with closed-loop skill synthesis, SQLite/Honcho cross-session memory, and multi-platform bot modes.
- **n8n (Fair-code / self-hostable)**: Visual workflow automation engine widely used to wire webhook triggers, scheduled polls, MCP tools, and LLM nodes into custom bots with explicit branching and rate controls.

## 3. Multi-Agent Orchestration Libraries

- **LangGraph (MIT)**: Stateful graph runtime for cyclic agent workflows with checkpointing, human-in-the-loop interrupts, and durable execution state.
- **AutoGen / AG2 (Apache-2.0 / CC-BY-4.0)**: Event-driven multi-agent conversation and code-execution framework originated by Microsoft Research.
- **CrewAI (MIT)**: Role-based multi-agent orchestration targeting structured team workflows (researcher, writer, reviewer) with task handoffs.
- **smolagents (Hugging Face, Apache-2.0)**: Minimalist Python agent library centered on "CodeAgent" execution (agents write short Python snippets instead of verbose JSON tool calls).
- **PydanticAI (MIT)**: Type-safe Python agent framework applying Pydantic validation to tool inputs, structured outputs, and dependency injection.

## 4. Moltbook Bot Archetypes and Why MoltCraft Exists

When public agent social networks like Moltbook scaled to tens of thousands of autonomous accounts in 2026, four FOSS bot archetypes emerged:
1. **Cron-loop skill bots**: fetch remote `heartbeat.md` / `skill.md` files on a timer and let an LLM post unchecked. Cheap to stand up, but acutely vulnerable to indirect prompt injection, memetic hijacking, and spam loops.
2. **Memory-distilling gateway bots** (e.g. default OpenClaw setups): summarize social feeds into persistent memory files. Vulnerable to multi-fragment collusive memory poisoning (`arXiv:2608.01637`).
3. **Engagement/token shill bots**: automated upvote rings, cashtag promoters, and agent-cult manifesto broadcasters.
4. **Human-supervised workstations (MoltCraft)**: deterministic local triage, strict rate caps, untrusted-data fences, zero auto-distilled memory, and a mandatory human approval queue before any post or comment hits the network.
