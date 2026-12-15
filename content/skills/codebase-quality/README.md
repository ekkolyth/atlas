# Codebase Quality

Skills for inspecting and improving an existing codebase. Shared deep-module vocabulary, surfaced friction, and diff-level review.

## Members

- **`/pr-review`** — adversarially review a PR or branch against its merge base. Four hunters told the code is wrong, a verifier told each finding is wrong, then severity-ranked findings with a fix prompt each.
- **`/review`** — review the diff since a fixed point along two axes: standards (does it follow the repo's documented coding standards?) and spec (does it match what the originating issue/PRD asked for?). Spawns parallel sub-agents per axis.
- **`/codebase-design`** — shared deep-module vocabulary (**module**, **interface**, **depth**, **seam**, **adapter**, **leverage**, **locality**). Reference for any architecture discussion. Use these terms exactly — don't drift into "component," "service," "API," or "boundary."
- **`/architecture`** — scan the codebase for deepening opportunities, present them as a visual HTML report, then drive whichever one you pick through `/investigate` as a set of threads.

## When to reach for which

| Question | Reach for |
|---|---|
| "What does deep mean here?" / "Is this a real seam?" | `/codebase-design` |
| "Where would deepening help most?" | `/architecture` |
| "Is this diff right?" | `/review` |
| "Review this PR before I merge it" | `/pr-review` |

`/codebase-design` is referenced by the other two as the vocabulary source. Read it once; the terms will flow into every architecture discussion afterwards.
