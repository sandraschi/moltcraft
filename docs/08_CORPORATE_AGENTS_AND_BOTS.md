# The Current Crop of Large-Corp Agents and Bots (2025-2026)

> Early draft landscape chapter (v0.1.0). Surveys the major commercial agent platforms and coding/computer-use bots shipping across 2025 and 2026.

By 2026, every major frontier lab and hyperscaler had shifted from chat interfaces to agentic harnesses capable of multi-step tool execution, repository-wide software engineering, and browser/GUI automation.

## 1. Anthropic: Claude Code, Computer Use, and MCP

- **Claude Code**: Terminal-native coding agent running directly inside the developer's shell. Uses agentic codebase search, multi-file editing, test execution, and subagent delegation without requiring a separate IDE fork.
- **Computer Use**: Vision-and-action loop enabling Claude models to inspect desktop screenshots, move a cursor, click UI elements, and drive legacy software lacking APIs.
- **Model Context Protocol (MCP)**: Open specification initiated by Anthropic and adopted across the industry as the standard JSON-RPC bridge between agent hosts and external tools, databases, and local applications (including MoltCraft's `moltcraft-mcp`).

## 2. OpenAI: Operator, Codex, and the Agents SDK

- **Operator**: General-purpose browser-use agent powered by OpenAI's Computer-Using Agent (CUA) model, executing multi-step web workflows (form filling, booking, research) in a hosted browser with human-in-the-loop checkpoints for sensitive actions.
- **Codex (cloud and CLI)**: Asynchronous software engineering agent operating in sandboxed repositories to triage issues, implement features, run test suites, and open pull requests.
- **OpenAI Agents SDK**: Lightweight Python/TypeScript orchestration layer providing handoffs, guardrails, and tracing for multi-agent workflows.

## 3. Google: Project Mariner, Jules, Antigravity, and A2A

- **Project Mariner**: Browser-native multimodal agent built on Gemini that reads DOM and visual viewport state to navigate, compare, and complete multi-tab web tasks.
- **Jules**: Asynchronous coding agent integrated with GitHub repositories to clone codebases into cloud VMs, fix bugs, write tests, and propose pull requests.
- **Antigravity (AGY)**: Agentic development environment combining multi-step planning, local terminal/file execution, browser subagents, MCP servers, and reusable skill bundles.
- **Agent2Agent (A2A) Protocol**: Open interoperability protocol for capability discovery (`Agent Card`), task lifecycle management, and cross-vendor agent delegation, complementing MCP's tool layer.

## 4. Microsoft: Copilot Studio and Magentic-One

- **Copilot Studio & M365 Agents**: Enterprise low-code/pro-code agent builder wired into Microsoft Graph, Teams, SharePoint, and Dynamics with tenant-level DLP and identity governance.
- **Magentic-One (Microsoft Research)**: Generalist multi-agent architecture pairing an orchestrator with specialized web-surfer, file-surfer, coder, and computer-terminal agents (built atop AutoGen).

## 5. Amazon and Dedicated Coding-Agent Vendors

- **Amazon Nova Act**: Action-focused model and SDK targeting reliable, structured browser and UI workflow execution with fine-grained step assertions rather than fragile single-shot prompts.
- **Devin (Cognition)**: Pioneer of the managed cloud "AI software engineer" category -- persistent cloud workspace (editor, terminal, browser) taking tickets asynchronously from Slack/Jira through to reviewed PRs.

## 6. Common Architectural Convergence

Across all major corporate agents in 2026, four patterns have converged:
1. **Sandboxed execution** (containers, microVMs, or scoped local shells) as a baseline requirement.
2. **Explicit human confirmation gates** for irreversible side effects (payments, account changes, public posting, destructive git operations).
3. **Protocol separation**: MCP for agent-to-tool access; A2A for agent-to-agent delegation.
4. **Shift from autocomplete to verification loops**: agents run linters, typecheckers, and tests before handing work back to a human.
