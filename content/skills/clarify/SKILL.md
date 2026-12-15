---
name: clarify
description: "[atlas] use when the user didn't follow the last message and wants it re-pitched"
disable-model-invocation: true
---

The last message didn't land. Re-pitch it, and make this turn the re-pitch alone.

- **Start where the user is.** One or two sentences of context: what we were doing, and what changed since they last followed.
- **Then the point**, in Simplified Technical English: short sentences, one idea each, concrete subjects, active verbs.
- **Use the project's words.** Take canonical terms from the atlas `vocabulary/` entries at `.agents/atlas/`. Spell out any name, label, or shorthand coined earlier in the session the first time it appears.
- **Keep references stable.** Decision numbers and option letters stay as they were.
- **End with the ask** — the one thing you need from the user, if anything.
