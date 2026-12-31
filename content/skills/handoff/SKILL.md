---
name: handoff
description: "[atlas] use when work is being passed to another agent, session, person, or repo and needs a pickup document"
argument-hint: "What will the next session be used for?"
---

Write a handoff document so a fresh agent can continue the work. Output directly in chat — do NOT write to a file. The user copies it into a new agent.

The output satisfies the **Handoff** contract in [the artifact contract](../investigate/references/artifacts.md).

## Inputs

Handoff packages work from three shapes, not only an ad-hoc chat:

- **The current conversation**, compacted for a fresh agent to continue.
- **A group from `/triage`** — one domain's worth of threads, each with root cause + agreed fix. `/triage` emits one handoff per group against this same contract.
- **An unfixable-here root cause from `/diagnose`** — investigation is done, the fix needs another repo, another person, or a user decision.

In every case, carry the root cause / evidence into Context and Required edits — a root cause is worth more to the next agent than the original symptom, so state it, don't restate the bug report.

**Done when** the input's root cause (or, for an ad-hoc chat, the current objective) is identified and ready to carry into the sections below.

## Output shape

Fill exactly these sections, in this order. Nothing else. No footer, no "project rules" summary, no meta commentary.

```
# Handoff: <one-line title>

## Objective
<one paragraph: what the next agent must accomplish>

## Context
<links + short pointers to prior artifacts (PRDs, plans, ADRs, issues, commits, PRs, diffs). Reference by path or URL — never restate their content.>

## Scope
<explicit boundaries: files/dirs to touch, files/dirs NOT to touch>

## Required edits
<numbered list of concrete changes the next agent must make>

## Suggested skills
<zero or more skill names from the allowlist below, each with a one-line reason>
```

The title is an `#` heading, not a bare line — its own sections are `##`, so a
plaintext title reads as body text that happens to sit above them.

**Done when** every section above is filled (or, for Suggested skills, explicitly `_none_`), the title is a heading, no line recites a rule the next agent already loads, and nothing beyond those sections appears in the output.

## Anti-restatement rule

This is the section that gets ignored most, so read it twice. The next agent auto-loads this repo's rules — and whatever always-on instruction file the harness reads — before its first turn. Do NOT restate, quote, summarise, or "remind" about any of it: commit style, naming, testing, comment style, logging, verification, git workflow, styling, forms, schemas, and the rest. If a rule is directly load-bearing for the task, reference it by filename only — never quote.

Do not duplicate content already in PRDs, plans, ADRs, issues, commits, or diffs. Point at them.

## Suggested-skills allowlist

Only names from the list below may appear in the "Suggested skills" section. Nothing else. In particular: NO skill from an externally-installed plugin — anything in `<namespace>:<name>` form — NO unscoped external skill name, NO invented name.

**Skills shipped by this rule/skill package**:

architecture, atlas-init, atlas-integrate, atlas-log, atlas-migrate, atlas-recall, authoring-rules, blueprint, brand-kit, canvas, changeset, clarify, codebase-design, commit, convex, design, dev-stack, diagnose, dream, git-guardrails, github-ci, handoff, ideas, implement, investigate, learn, markup-from-image, merge-config, migration-guide, minutes, nextjs, postgres, pr, pr-feedback, pr-merge, pr-review, reflect, relay, repair, resolve-conflicts, review, rust, secure, spec, tailwind, tanstack-form, tanstack-pacer, tanstack-query, tanstack-start, tanstack-table, teach, testing, testing-audit, ticket, todo, triage, ui-audit, unify, watch, wiki, writing-for-agents, zod

Suggest only names from the list that are installed.

Reference each as a bare name (`repair`, `commit`, `review`) or with a leading slash (`/repair`, `/commit`). Do NOT prefix with a namespace of any kind.

If none of the allowlisted skills fit, write `_none_` under the Suggested skills section — do not invent one.

## Other rules

Redact secrets: API keys, tokens, passwords, PII.

If arguments were passed to `/handoff`, treat them as the next session's focus and tailor Objective + Required edits accordingly.
