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
<zero or more skill names the allowlist below permits, each with a one-line reason>
```

The title is an `#` heading, not a bare line — its own sections are `##`, so a
plaintext title reads as body text that happens to sit above them.

**Done when** every section above is filled (or, for Suggested skills, explicitly `_none_`), the title is a heading, no line recites a rule the next agent already loads, and nothing beyond those sections appears in the output.

## Anti-restatement rule

This is the section that gets ignored most, so read it twice. The next agent auto-loads this repo's rules — and whatever always-on instruction file the harness reads — before its first turn. Do NOT restate, quote, summarise, or "remind" about any of it: commit style, naming, testing, comment style, logging, verification, git workflow, styling, forms, schemas, and the rest. If a rule is directly load-bearing for the task, reference it by filename only — never quote.

Do not duplicate content already in PRDs, plans, ADRs, issues, commits, or diffs. Point at them.

## Suggested-skills allowlist

Only skills this package installed may appear in the "Suggested skills" section: the installed skills whose description starts with `[atlas]`. That includes the ones only the user can start, such as `/implement`, `/relay`, and `/pr`. Your own skill list leaves those out, so read their descriptions from the skills folder. Nothing else. In particular: NO skill from an externally-installed plugin — anything in `<namespace>:<name>` form — NO unscoped external skill name, NO invented name.

Reference each as a bare name (`repair`, `commit`, `review`) or with a leading slash (`/repair`, `/commit`). Do NOT prefix with a namespace of any kind.

If none of the allowlisted skills fit, write `_none_` under the Suggested skills section — do not invent one.

## Other rules

Redact secrets: API keys, tokens, passwords, PII.

If arguments were passed to `/handoff`, treat them as the next session's focus and tailor Objective + Required edits accordingly.
