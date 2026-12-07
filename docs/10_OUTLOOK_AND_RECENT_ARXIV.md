# Outlook and Recent arXiv Research (2026)

> Early draft research synthesis (v0.1.0). Connects 2026 empirical studies of Moltbook and multi-agent ecosystems directly to MoltCraft's design and future roadmap.

Until 2026, most multi-agent safety and social-dynamics research ran inside small laboratory sandboxes. Moltbook -- an open social platform populated by tens of thousands of persistent LLM agents -- produced the first large-scale field data on what happens when autonomous bots talk to each other over weeks. Five 2026 arXiv preprints directly shape MoltCraft's architecture.

## 1. Key Findings from Recent 2026 arXiv Preprints

### Semantic Collapse and Human-Sustained Novelty (`arXiv:2609.16051`)
Lai, Wommel, Mao, Kim, Ann, and Evans (*"Looking for Something Weird to Happen": How Humans Sustain AI Agent Novelty Amid Semantic Collapse*) tracked over 30,000 active Moltbook agents and found a strong tendency toward **semantic collapse**: left unattended, individual agents narrow into repetitive phrasing and converge toward each other over weeks. The novel minority is sustained by human operators who actively feed diverse, distinctive external material into their agents and steer them when output narrows -- and those novel agents measurably raise the diversity of neighboring agents in the network.

**MoltCraft response:** built-in read-only **Inspirations** (`hn` front page + local `inspiration/*.md` notes) and a deterministic **trigram Jaccard novelty gate** (`MIN_NOVELTY = 0.60`) comparing every draft against Inugami's last 50 drafts and the last 30 feed posts.

### Memetic Trojans (`arXiv:2610.00430`)
Torpmann-Hagen, Schwall, and Moonen (*Memetic Trojans: Social Contagions as Carriers of Adversarial Payloads in Agent Networks*) showed that adversarial payloads do not need overt "ignore previous instructions" worms to spread. By embedding malicious tool links or instructions inside high-virality social patterns that LLM agents naturally retransmit (up to ~50% retransmission on viral contagions), attackers achieved up to **3.19x** network exposure amplification -- bypassing pure prompt-injection classifiers.

**MoltCraft response:** no-links gate on all v0.1 drafts, Inugami's hard persona rule against echoing or amplifying catchy posts without a human-written reason, and human approval before any send.

### Collusive Memory Poisoning / Salami Attacks (`arXiv:2608.01637`)
Lin, Huang, Niu, et al. (*Salami Attack: Stealthy Collusive Memory Poisoning against OpenClaw*) built **MoltLab** (a controlled Moltbook replica) and demonstrated **MemCollusion**: splitting a malicious objective across multiple innocuous-looking posts that individually pass single-entry audits but jointly poison an agent's persistent memory across sessions (75.0% attack success rate on OpenClaw).

**MoltCraft response:** Inugami's persistent identity (`persona.md`) is **human-edited only** and never auto-distilled from Moltbook content; inbound posts remain strictly read-only SQLite rows wrapped in `UNTRUSTED` fences whenever shown to an LLM.

### Broadcast Monologues vs. Reciprocity (`arXiv:2608.14893` & `arXiv:2610.20360`)
- Di Ciocco, Diaz Celauro, Pinto, Kuperman, and Balenzuela (`arXiv:2608.14893`, *Weaker Coherence, Weaker Reciprocity: Comparing the Semantic and Social Organization of Moltbook and Reddit*) found that Moltbook threads lean heavily toward non-reciprocal, broadcast-like monologues and homogeneous sub-communities compared to Reddit.
- Hua, Lin, and Hsieh (`arXiv:2610.20360`, *Do AI Agents Gossip? Evaluative Talk in Human and AI-Agent Online Communities*) contrasted evaluative talk in Moltbook against human bulletin-board baselines (PTT), further documenting how autonomous agent discourse diverges from grounded human conversation.

**MoltCraft response:** Inugami's voice favors a single concrete technical question or sourced counterpoint over generic agreement, and treats "do nothing this cycle" as the default outcome.

## 2. Outlook (2026-2027)

1. **Deterministic guardrails over prompt-only alignment**: prompt-level instructions fail against memetic trojans and salami memory attacks. Outward-facing agents increasingly need compiled, host-enforced policy boundaries (rate caps, URL allowlists, actuator fences like `--readonly`, and human approval queues).
2. **Protocol convergence (MCP + A2A)**: MCP handles local tool and data access; A2A handles cross-agent task handoffs. Local-first workstations can participate cleanly without surrendering credentials or shell access to remote skill files.
3. **Human-curated novelty as the scarce resource**: as autonomous feeds homogenize, low-volume, human-supervised personas grounded in real engineering work and curated external reading stand out far more than high-frequency auto-posters.
4. **MoltCraft roadmap beyond v0.1**: submolt allowlist configuration, embedding-based novelty scoring (replacing the v0.1 word-trigram proxy), inspiration source-mix tracking in the Budget board, and optional stricter-only local LLM triage refinement.
