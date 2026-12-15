---
name: wiki
description: "[atlas] use when a map of every skill and when to reach for each is needed"
disable-model-invocation: true
---

# Wiki

## Pipelines

```
FEATURES   dream → spec ─┬→ blueprint → implement → pr-review (once) → delegated repairs
                         └→ ticket
AGREED     conversation → implement (captures execution brief; same review/repair finish)
BUGS       diagnose → [user approves] → repair   (repair also runs alone on a known cause)
PR         pr → watch
           pr → pr-review → fix prompts → another agent
BUG BATCH  triage → group → diagnose per group → handoff per group
QUALITY    architecture → dream
```

## Features

- `dream` — the conversation has an idea in it; turn it into an approved design.
- `spec` — a design is approved; write it up.
- `ticket` — capture the work instead of building it now.
- `blueprint` — a spec exists; break it into a test-first task plan.
- `implement` — build agreed work from a plan or settled conversation; capture missing execution context automatically, then use the same review gates.
- `review` — check a branch against the standards and against its spec.
- `canvas` — something is clearer shown than told; put mockups and diagrams in the browser.
- `pr-review` — adversarially review a PR or branch against its merge base; severity-ranked findings plus per-finding fix prompts.
- `unify` — two planning docs overlap and parallel agents would collide.
- `commit` — lint, format, stage, commit.
- `pr` — push the current branch and open its PR; the one skill allowed to push.
- `watch` — a push is out; follow the deploys until green.

## Bugs

- `diagnose` — something is broken and the cause isn't known yet.
- `repair` — a diagnosis planned the fix; execute it.
- `triage` — a pile of reports needs grouping before any of it is diagnosed.
- `investigate` — unknowns need resolving before a decision or a fix.
- `resolve-conflicts` — a merge or rebase is stuck mid-conflict.

## Quality

- `reflect` — retrospective on a session, runs, or the workflow; ranked suggestions for the agent's environment.
- `architecture` — spare time; find where the codebase should get deeper.
- `codebase-design` — designing a module's interface or placing a seam.
- `design` — build, restyle, or review UI.
- `ideas` — compare two to four UI variants in the app and pick one.
- `brand-kit` — turn a product idea into an identity board.
- `markup-from-image` — turn a screenshot or mockup into unstyled markup.
- `ui-audit` — consumer code has drifted from the UI primitives.
- `testing-audit` — inspect tests and verification infrastructure for false confidence, brittle assertions, and redundant work.
- `testing` — writing or reviewing a test without false confidence.

## Project memory

- `atlas-recall` — read the record before proposing a change.
- `atlas-init` — no atlas yet.
- `atlas-update` — record a decision, pitfall, constraint, or reference.
- `atlas-modeling` — pin a term to one canonical name.
- `atlas-tools` — look up or register the approved tool for a domain.
- `atlas-log` — a skill run needs its working folder under `.agents/logs`.
- `atlas-cleanup` — entries have drifted from the code they described.

## Writing

- `writing-fragments` — mine raw material before any structure exists.
- `writing-shape` — grow raw material into an article, paragraph by paragraph.
- `writing-beats` — assemble raw material as a narrative instead of an argument.
- `minutes` — turn meeting notes into a structured record.

## Crossing sessions

- `handoff` — the thread is full or the work should branch; pack it for a fresh agent.
- `/compact` (built-in) — stay in this conversation and let earlier turns be summarised. Use at a phase boundary, never mid-phase. `handoff` forks; `/compact` continues.

## Housekeeping

- `learn` — study a concept across multiple sessions.
- `atlas-migrate` — move a repo's atlas, docs, and local rules into `.agents/` and reinstall (one-off).
- `git-guardrails` — block destructive git commands with hooks.
- `writing-for-agents` — writing or editing a skill, rule, `AGENTS.md`, or any doc an agent reads.
- `clarify` — the last message didn't land; re-pitch it.
