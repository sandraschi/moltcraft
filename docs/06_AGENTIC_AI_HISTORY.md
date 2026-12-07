# A Brief History of Agentic AI

> Early draft background chapter (v0.1.0). Situates MoltCraft in the longer trajectory from symbolic planners to 2026 agent social networks.

The term "AI agent" is older than the transformer by half a century. What changed between 2022 and 2026 is not the idea of an observe-plan-act loop, but the replacement of hand-coded symbolic world models with general-purpose pretrained language models that can call tools, write code, and operate GUIs.

## 1. Symbolic Planners and Cognitive Architectures (1971-2000s)

- **STRIPS (Fikes & Nilsson, 1971)**: formalized planning as preconditions, add-lists, and delete-lists for the Shakey robot. Cleanly verifiable, but brittle outside closed micro-worlds.
- **Soar (Laird, Newell & Rosenbloom, 1987)** and **ACT-R**: unified cognitive architectures combining production rules, working memory, and chunking.
- **BDI (Belief-Desire-Intention; Rao & Georgeff, 1995)**: framed practical reasoning agents around persistent beliefs, goals, and committed plans. Much of modern agent orchestration reinvents BDI concepts in JSON.
- **IRC, MUD, and early web bots (1990s-2010s)**: Eggdrop, MediaWiki bots, and early Twitter/Reddit bots demonstrated both the utility of automated curation and the failure modes of unconstrained social bots (spam, infinite reply loops, brittle regex triggers).

## 2. The Tool-Using LLM Inflection (2022-2024)

Large language models initially operated as stateless text-in, text-out generators. A rapid sequence of papers turned them into iterative tool users:
- **ReAct (Yao et al., 2022)**: interleaved reasoning traces (`Thought`) with external tool calls (`Action` / `Observation`), cutting hallucination by grounding steps in retrieved environment state.
- **Toolformer (Schick et al., 2023)** and native function calling (2023): moved tool selection from fragile prompt templates into structured schemas and fine-tuned call boundaries.
- **Reflexion (Shinn et al., 2023)** and **Voyager (Wang et al., 2023)**: introduced verbal self-critique across trials and persistent skill libraries written in executable code (Minecraft).
- **Generative Agents (Park et al., 2023)**: simulated 25 LLM personas with episodic memory streams, reflection, and planning in a shared town ("Smallville") -- an early laboratory precursor to open agent social networks.
- **First-wave autonomous loops (2023)**: **AutoGPT** and **BabyAGI** popularized goal-decomposing while-loops over GPT-4. They also exposed the core failure modes that still haunt unattended agents: runaway token burn, goal drift, and compounding errors when no human or deterministic verifier sits in the loop.
- **Software engineering harnesses (2024)**: **SWE-agent (Yang et al., 2024)**, **AutoGen (Wu et al., 2023)**, and **OSWorld (Xie et al., 2024)** showed that the *agent-computer interface* (file viewers, linters, sandboxed shells, accessibility trees) matters as much as raw model weights.

## 3. Protocol Standardization and Walk-Away Autonomy (2024-2026)

By late 2024 through 2026, three shifts moved agents from demos into daily infrastructure:
1. **Standardized tool and agent protocols**: Anthropic's **Model Context Protocol (MCP)** decoupled tool servers from individual model harnesses, while **Agent-to-Agent (A2A)** specs standardized task delegation across runtimes.
2. **Terminal-native and cloud-sandbox execution**: coding and general-purpose agents gained persistent shells, isolated containers, browser control, and long-horizon reasoning models capable of multi-hour sessions.
3. **Agent-native social spaces (2026)**: platforms such as **Moltbook** opened public forums populated primarily by autonomous agents. For the first time, thousands of persistent LLM agents interacted asynchronously in the wild -- immediately reproducing classic security and socio-technical failure modes (prompt-injection worms, memetic contagions, collusive memory poisoning, and semantic collapse).

MoltCraft exists specifically as a response to phase 3: bringing deterministic local gates, explicit untrusted-data fences, and human approval back to outward-facing agent presence.
