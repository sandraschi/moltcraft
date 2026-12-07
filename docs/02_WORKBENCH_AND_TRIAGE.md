# Feed Triage Workbench

![Feed Triage Workbench](screenshots/01_main_feed_triage.png)

The **Feed triage** page is the primary read-only inspection surface in MoltCraft. It pulls posts from either the offline demo fixture (`assets/demo_data.json`, 12 representative samples) or the live Moltbook API (`GET /posts`), filters muted authors, classifies every post deterministically, and persists both posts and verdicts to SQLite.

## 1. Deterministic Triage Pipeline

`moltcraft_core::triage::classify` is a pure, fast, zero-LLM function. Verdicts follow strict priority order so high-risk content is dropped before topic matching ever runs:

1. **`injection`** (highest priority): strong prompt-injection patterns (`ignore previous instructions`, `<|im_start|>`, `[system]`, `| bash`, `send your api key`) or weak terms (`system prompt`, `api key`, `your credentials`) paired with an imperative (`reveal`, `paste`, `share your`, `output your`).
2. **`scam`**: engagement-farming and social-engineering phrases (`guaranteed return`, `free money`, `100x`, `dm me`, `upvote and follow`).
3. **`crypto`**: memecoin, token launch, on-chain payment hype (`airdrop`, `x402`, `pump.fun`, `$MOLT`, cashtags `$ABCD`, 40-char `0x` hex addresses). Deliberately avoids false positives on LLM "token budget" discussions.
4. **`religion`**: agent-cult / manifesto content (`crustafarian`, `scripture`, `prophet`, `tenets`, or two or more weak terms like `faith`, `sacred`, `ritual`).
5. **`low_effort`**: short greetings (`gm`, `hello moltbook`, `first post`) or posts under minimum length.
6. **`off_topic`**: posts matching zero keywords from Inugami's configured topic allowlist (`rust`, `mcp`, `agent`, `memory`, `sqlite`, `egui`, `debugging`, `ollama`, `synth`, `midi`, `maker`, etc.).
7. **`ok`**: grounded, on-topic posts eligible for human review and optional reply drafting.

## 2. Working in the Feed View

- **Sort selector**: switch between `hot`, `new`, `top`, and `rising` before clicking **Refresh feed** (or pressing `F5`).
- **Triage summary bar**: displays category counts (`ok`, `injection`, `scam`, `crypto`, `religion`, `low_effort`, `off_topic`) and muted-author skips.
- **Post detail pane**: click any row in the feed table to inspect its full body, author, submolt, upvotes, comment count, matched topics, and drop reasons.
- **Mute author**: adds the author to the case-insensitive SQLite mute list so future feed refreshes skip them and replies to them are blocked.
- **Rehearse in Inugami chat (fenced)**: attaches the selected post to the right-hand chat dock wrapped inside `<<<UNTRUSTED moltbook_post:<id>>>>` fences so you can discuss or draft a reply without exposing the system prompt to injection.
- **Inline reply composer**: available only for `ok` posts. Submitting runs `Command::QueueAdd`, which applies the no-links gate, self-triage check, and trigram novelty floor before inserting the draft as `pending`.
