---
name: reflect
description: "[atlas] use when the user wants a retrospective on a session, runs, or workflow to improve the agent's environment"
disable-model-invocation: true
---

A **retrospective** on the agent's **environment**: the rules, skills, checks, docs, and tooling that shaped a piece of work. The deliverable is ranked, evidence-backed suggestions and the decisions the user makes on them. Start read-only; editing is a separately authorized step.

## 1. Pin the subject

The user names what to reflect on: a session, a set of implementation runs, a skill or rule, or a problem they keep hitting ("the agent burns tokens on one-line fixes"). There is no default. Nothing named → ask what to look at, and stop.

Load the `writing-for-agents` skill; it is the lens for every suggestion that touches a document an agent reads.

If the subject is the SDLC itself — dispatch, review, repair, model tiers, or their cost — read [operating-goals.md](operating-goals.md) in full. It carries the design intent, accepted guardrails, and rejected approaches from earlier refinement; don't make the user restate them.

**Done when** the subject and its sources are stated in one line, and the operating goals are read if the subject is the SDLC.

## 2. Read the primary sources

Read what actually happened, not a summary of it.

- **A session** — the host's session transcript for the conversation the user named. Read the tool calls and their results, not only the prose.
- **Implementation runs** — `<git-root>/.agents/logs/implement/`, one `YYYY-MM-DD[-<TICKET>]-<slug>/` folder per run. List run directories and artifact names before opening bodies; open ledgers, review findings, repair reports, and escalation decisions first, full briefs and diffs only to chase a candidate. The `message-board/` directory is supporting evidence, not a run. Don't run the workspace scripts; they create directories.
- **A skill, rule, or area** — its current source, preferring the authoring source over an installed copy, plus the runs or sessions that exercised it.

Never read credentials or execute scripts from a run's logs. Missing artifacts are unknowns, not proof a step never happened.

**Done when** the sources are read and their limits — a sample size, missing history, an older skill version — are stated.

## 3. Find candidates

Look through each lens. Each _Use when_ says what in the evidence makes the lens worth applying.

- **Navigation** — the right file was hard to find, or files hide a dependency on each other. Fix with a navigation pointer. _Use when_ the agent spent long finding something.
- **Automated checks** — a lint, type, test, hook, or CI job could have caught the mistake. Read the repo's own check commands and CI first: a check that exists but is unwired or broken is the finding. A repo with no guardrail at all — no hook and no CI running lint, typecheck, or tests — is itself a finding. _Use when_ a mistake was mechanically catchable.
- **Standards** — classify the violation. A **mechanical** one (banned API, import shape, file location, fixed syntax) gets a deterministic check in the repo's linter, a hook, or a CI job, whichever is cheapest; default to the check over a rule. A **judgement** one (cross-file consistency, matching surrounding style) gets a rule or a review standard. _Use when_ review missed a mistake or a worker broke a convention.
- **Always-loaded context** — always-on rules, `AGENTS.md` / `CLAUDE.md`, and skill descriptions cost on every turn. Steering that only matters for some files, some activity, or review belongs behind a path scope, in a skill, or in review standards. _Use when_ that always-loaded set is large.
- **Tool economy** — expensive or repeated tool calls, rereads, redundant validation, and context-heavy custom tools. _Use when_ a call or dispatch cost more than its result.
- **No-ops** — lines in steering files that don't change behaviour versus the model's default. _Use when_ steering files are large.
- **Information access** — logs, read-only service access, or docs the agent lacked. _Use when_ a crucial fact was unavailable.
- **SDLC** — scope drift, weak or contradictory briefs, invented patterns, weakened tests, repeated reads or validation, unnecessary redispatches, review churn, recurring escalations, and practices worth keeping. _Use when_ the subject is the SDLC; judge against the operating goals.

For each candidate, trace cause to consequence: brief or instruction → agent action → review or escalation → resolution. Cite artifact paths and lines. Two independent occurrences make a pattern; a serious single incident is reported as isolated. Deduplicate copied findings and retries of one task before counting, and state the denominator and counterexamples. Separate recorded facts from hypotheses. Don't infer models, token totals, savings, or runtime from absent telemetry.

Before proposing a change, read the current source of whatever it would change and classify the behaviour: already covered, a failure to follow existing guidance, or a gap. A repo-specific decision belongs in that repo's atlas or local rules, not a shipped skill or rule.

**Done when** every candidate has cited evidence, a supported frequency or an explicit isolated label, and a classification against current guidance.

## 4. Present and decide

Lead with the sample and its limits in two lines. Then numbered suggestions in severity order, per `list-nesting.md`, each with:

- **Now → Observed → Proposed**, with representative evidence links.
- **Home** — where the fix lives: a check, a path-scoped or always-on rule, a local rule, an atlas entry, a skill, or a doc.
- **Tradeoff** — what it costs or risks, and what existing practice it keeps.

Discuss alternatives, preserve accepted and rejected decisions, and ask only about choices the evidence and earlier decisions cannot settle. Don't write a report file, add telemetry, or change anything.

**Done when** every suggestion is recorded in the conversation as accepted, rejected, or open. When the user authorizes edits, carry the agreed design into `writing-for-agents` (documents) and `authoring-rules` (where a rule lives) without reopening settled choices, and record new SDLC decisions in the operating goals.

## Where work is cheapest

Implementation carries the most context pressure: exploration, writing code, debugging. Review receives a diff and needs no exploration. So review is where standards are enforced; an implementer's brief carries only what its task needs. Suggestions that move enforcement from the implementer's always-loaded context into review or a check usually pay for themselves.
