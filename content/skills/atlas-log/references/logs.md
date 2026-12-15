# The logs layout

Logs hold the working files a run produces and nobody else publishes: briefs, reports, review packages, and ledgers. Specs and plans are not logs; [the artifact contract](../../investigate/references/artifacts.md) places them.

## Where a file goes

Every log file lives at:

```
<git-root>/.agents/logs/<skill>/<run>/<file>
```

- **`<skill>`** — the skill that started the run: `implement`, `blueprint`, `diagnose`, `repair`, `review`, `pr-review`, `dream`. Work no skill owns goes under `adhoc`.
- **`<run>`** — `YYYY-MM-DD-<slug>`, or `YYYY-MM-DD-<TICKET>-<slug>` when a ticket is in play. The date is the day the run started. `<TICKET>` is the tracker key exactly as the tracker prints it (`EKK-40`). `<slug>` is lowercase kebab-case naming the work in a few words.
- **`<file>`** — `<role>[-<n>]-<kind>.md`: `task-3-brief.md`, `task-3-report.md`, `review-g2.md`, `repair-g4-report.md`, `diagnosis.md`. Logs and diffs keep their own extension.

Examples:

```
.agents/logs/implement/2026-09-24-EKK-31-recipe-page-redesign/ledger.md
.agents/logs/blueprint/2026-09-11-cfg-dev-per-harness-rules/plan-review.md
.agents/logs/adhoc/2026-10-02-hermes-deploy/repair-report.md
```

The logs root and each `<skill>/` folder hold run folders only. A loose file at either level is misfiled. The one standing exception is shared state a skill's own scripts own across runs, such as `implement/message-board/`. Canvas's port and token files live in `.agents/state/canvas/`, outside logs.

## Nested runs

A skill called by another skill writes into the caller's run folder. `/implement` dispatching `/pr-review` or `/repair` keeps every artifact under `implement/<run>/`, so one run reads from one place. A skill opens its own run folder only when the user invoked it directly.

## Assigning a report path

Before any dispatch, resolve the run folder, create it, and hand each subagent a full path inside it. Reuse the run folder, original date included, when resuming the same work; pick a new slug, never an overwrite, when the folder belongs to different work.
