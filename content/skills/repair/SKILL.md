---
name: repair
description: "[atlas] use when executing a fix a diagnosis already planned — failing test first, minimal diff"
---

# Repair

Repair starts from a stated root cause, never a symptom. A new or changed model,
contract, design, or unresolved tradeoff returns to the human; do not invent it
while fixing. The router-resolved `verification.md` rule owns the testing
standard.

Choose one mode before reading further:

- **Delegated repair** — a parent supplied the bounded cause, scope, owned files,
  report path, and verification. Read [delegated.md](delegated.md) only.
- **Standalone repair** — no parent owns orchestration. Read
  [standalone.md](references/standalone.md) only.
