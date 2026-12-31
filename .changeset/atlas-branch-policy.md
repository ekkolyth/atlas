---
"@ekkolyth/atlas": patch
---

Record each repo's branch and merge policy in `tools/branch-policy.md`: which branch PRs target, what each long-lived branch accepts, how it merges, and how release PRs move. `atlas-init` asks for it, and `/pr` and `/pr-merge` follow it. To add it to an existing atlas, run `/atlas-init tools branch-policy`; without it, both skills work as before.
