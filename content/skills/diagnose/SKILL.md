---
name: diagnose
description: "[atlas] use when a bug, test failure, or build break needs its root cause found before any fix is written"
---

A symptom is where a defect surfaces; the **root cause** is where it originates. Fixing the first without finding the second creates two bugs where there was one.

## The Iron Law

```
NO PROPOSED FIX WITHOUT ROOT CAUSE INVESTIGATION FIRST
```

## The hard stop

This skill changes no code. Not a line, not a config value, not a "one-character obvious" fix — the boundary is the skill, and a fix applied here is the skill failing rather than the skill being efficient.

Temporary diagnostic instrumentation and scratch reproduction/probe harnesses are the exceptions, never production fixes. Remove instrumentation before delivery; retain reusable harnesses only in the existing run workspace, referenced by the plan, not as tracked code changes.

The deliverable is a thread set plus the fix written as a **Plan** per [the artifact contract](../investigate/references/artifacts.md) — fix-shaped: the root cause is the spec it derives from, and each task names the files it touches. Then stop and wait. `/repair` executes that plan when the user says go. The router-resolved `verification.md` rule owns the shared standard for behavioral, mechanical, and unavailable-environment evidence.

## Threads

Findings are **threads**, in `investigate`'s unit and format: one question, its cited evidence, its resolution slot. Never invent a second presentation for them.

Reach for `investigate` directly whenever a thread turns out to be a question the code can answer rather than a defect to trace.

**Track this run on the task surface.** Seed it with this skill's phases before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## Phase 0: Consult atlas

Invoke `/atlas-recall` with the symptom as a one-line query and `--files` set to the files behaving wrongly, plus any git blame implicates. The digest surfaces `pitfall` entries whose `trigger` matches — someone may have already recorded this exact footgun — and `decision` entries describing how the failing subsystem is meant to work.

Absent atlas: skip.

**Done when** the digest is read, or its absence confirmed.

## Phase 1: Root cause

1. **Read the error completely.** Stack trace, line numbers, paths, codes. The solution is often stated in it.
2. **Reproduce.** Run a command that reaches the reported failure and checks that exact symptom, not merely whether execution crashes. Preserve the command, working directory, required fixture/setup references, expected failure, and a short redacted observed result in the existing diagnosis report or plan. Prefer a fast, repeatable loop; for intermittent failures record attempts and failures rather than treating one green run as evidence. Minimize the scenario when useful without losing the triggering interaction, and retain the original scenario for post-repair verification. Not reproducible → gather more data; never guess forward from an unreproducible symptom.
3. **Check recent changes.** Git diff, recent commits, new dependencies, config and environment differences.
4. **Instrument every boundary** where the system has more than one component (CI → build → sign, API → service → database). Log what enters and what leaves each component, and whether config propagated. Run once, then read the evidence to find *which* boundary breaks before investigating *why*.
5. **Trace backward** when the error is deep in the call stack — where did the bad value originate, and what handed it in? Full technique in [`root-cause-tracing.md`](root-cause-tracing.md).

Use `frontier` for diagnosis and `fast` only for bounded evidence collection per the [dispatch policy](../investigate/references/model-tiers.md). Select compatible domain roles and concrete models; workers return evidence, not guessed causes. When called by a parent, persist the diagnosis at its report path and return compact status/path; the parent owns subsequent routing. Run on its own, keep reports and harnesses in a `diagnose/<run>/` folder per the [logs layout](../atlas-log/references/logs.md), whose path `../atlas-log/scripts/workspace diagnose <run>` prints.

**Done when** reproduction evidence is reusable by the repair worker and every observed symptom traces to a named origin, each cited `path/to/file:42`, with no step of the chain asserted from inference. If execution is unavailable, report the exact missing access or evidence as an open thread, not a completed reproduction.

## Phase 2: Pattern

1. **Find working examples** of the same thing in this codebase.
2. **Read the reference implementation completely** where one exists. Skimming a pattern is how a partial copy of it ships.
3. **List every difference** between working and broken, however small. "That can't matter" is an untested claim.
4. **Name the dependencies** the broken path assumes — components, config, environment.

**Sibling threads.** A root cause is usually a pattern, and a pattern usually has other instances. Search for them, and record each suspected site as **its own thread** — status, evidence, resolution — so the plan can rule each one in or out of scope explicitly. A sibling silently left out of scope is a defect nobody has been told about.

**Done when** the working/broken difference set is complete, and every suspected sibling site is a thread rather than a remark.

## Phase 3: Hypothesis

1. **Consider alternatives when ambiguous.** Briefly rank evidence-backed explanations and the prediction that distinguishes each; do not manufacture a fixed number for an obvious failure. Select one falsifiable hypothesis to test: "X is the root cause because Y; probe Z should show W." Keep this in the existing thread/report, not a new decision diary.
2. **Test it with the smallest possible probe** — one variable, and a probe rather than a fix. A read, a log line, a one-off script, a test that reproduces.
3. **Failed?** Update the alternatives against the result and select the next hypothesis. Never stack a second guess on the first; only one experiment changes one variable at a time.
4. **Don't know?** Say which part you don't understand and escalate it as an open thread rather than narrating around it.
5. **Three failed hypotheses = architectural suspicion, not a fourth guess.** When each attempt exposes new coupling somewhere else, or a fix would demand a large refactor, the pattern itself is the finding. Say so and ask the user before continuing.

**Done when** one hypothesis is confirmed by evidence, or the architectural finding is stated and handed to the user.

## Phase 4: Write the fix, do not apply it

Root cause in hand, ask whether the fix can be *specified* from that cause — not how big it is. Size routes nothing; a cause plus two sibling sites is three tasks and still a fix.

- **Specifiable** — the whole change follows from the root cause, whether that takes one task or several. Plan it fix-shaped: behavioral tasks name an adequate failing test before the change; mechanical/content-only tasks name the existing checks required by `verification.md`. `/repair` executes it.
- **Needs design** — the fix cannot be written down without a decision nobody has made: a contract to invent, a data model to reshape, two viable shapes with no basis to choose between them. At that point it has stopped being a fix and become a feature. Route to `/spec` → `/blueprint`, or straight to `/blueprint` when a spec already covers the area.
- **Not fixable here** — needs another repository, another person, or a decision only the user can make. `/handoff`, carrying the root cause rather than the symptom.

Carry the reproduction evidence from Phase 1 into the plan by reference, including any minimized harness and the original scenario. The repair worker should reuse it, not rediscover the bug.

Name a regression-test seam that exercises the actual triggering interaction — including callers, ordering, and boundaries where relevant — and explain briefly why it catches this defect. A shallow test that omits that interaction is not coverage. If no adequate seam exists, report the testing limitation and route the necessary decision to the orchestrator or human before repair; do not invent a testing architecture or silently waive the gate. Every executable behavioral repair plan names a failing test at an adequate seam, or an explicitly approved alternative verification with its coverage limits.

Scope stays at the root cause. No adjacent cleanup, no bundled refactor, no "while I'm in there" — those belong to their own threads.

**Done when** the thread set and plan or decision-needed handoff are delivered, reproduction evidence is linked, test-seam adequacy or its unresolved limitation is explicit, every sibling is in or out of scope, and instrumentation is removed with tracked code unchanged.

## Red flags

Each of these means stop and return to Phase 1:

- "Quick fix for now, investigate later."
- "Just try changing X and see."
- "It's probably X."
- "I don't fully understand it but this might work."
- "The reference is long, I'll adapt the pattern."
- Listing problems as fixes before any data flow was traced.
- One more attempt after two have failed.
- Each attempt exposing a new problem somewhere else.

Redirection from the user is the same signal — *stop guessing*, *is that actually happening?*, *are we stuck?* each mean an assumption went unverified.

## When there is genuinely no root cause

Sometimes the cause really is environmental, timing-dependent, or in someone else's system. Then the plan is the appropriate handling — a retry, a timeout, a clearer error, monitoring for next time — and the thread records what was investigated and ruled out.

Reach this conclusion by exhausting the phases, not by tiring of them.
