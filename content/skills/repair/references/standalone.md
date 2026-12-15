# Standalone repair

Create the repair report at startup, in a `repair/<run>/` folder per the [logs layout](../../atlas-log/references/logs.md), whose path `../../atlas-log/scripts/workspace repair <run>` prints.

## What `repair` needs

**A root cause you can state.** Not a plan file — a cause. `repair` is the framework a fix runs inside; where the cause came from is not its business.

Three ways in, all valid:

- **A fix-shaped plan** from `/diagnose` — a Plan per [the artifact contract](../../investigate/references/artifacts.md), each task naming its files and the failing test that must precede the change. Follow it; it governs.
- **Context already in this session.** The cause was found in this conversation, or the work that produced it is still in view. State it back in one or two sentences and carry on — re-running `/diagnose` to write down what you already know is ceremony.
- **A fix the user hands you** with the cause attached.

What is *not* enough is a symptom. "The page is blank", "the test is red", "it 500s sometimes" — those are starting points for `/diagnose`, not inputs to `repair`. The tell is whether you can name the mechanism: which value, at which boundary, becoming wrong in which way. If you cannot, you are about to guess at a fix and dress it as one, and every gate below will pass while fixing nothing.

**Say which of the three you are on, and state the cause, before touching a file.** A cause stated out loud is one the user can correct in a sentence; a cause left implicit gets discovered wrong three steps later.

**Done when** the root cause is stated in one or two sentences and its source is named — or the symptom has been sent to `/diagnose` and nothing has been edited.

Where a ticket names the bug, `issue-tracker.md` applies — move it to a `started` status before step 2, link the PR if one is opened, never close it.

## Machinery

Standalone only: reuse `implement`'s task briefs, group gates, and ledger from [`implement/SKILL.md`](../../implement/SKILL.md). Every dispatched repair worker receives delegated mode explicitly. Use `frontier` review and `mid` repair per the shared dispatch policy; resume the same worker for corrections where supported.

Read the [message board](../../implement/references/message-board.md) before the first task and post to it under the same rules — a `landmine` notice is exactly what a bug fix tends to produce, and the next agent through this file will want it.

Pass the plan path when one exists, or the stated cause and bounded scope otherwise. Say which failure is expected: **red is the point of step 2** for behavioral defects.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Learn the test process, once

Before the first task, read the project's approved testing tooling and conventions — the local rules layer and the atlas `tools/` entry for the testing domain. That is where the runner, the test file placement, and the naming style live. This skill dictates none of them.

Nothing recorded → ask the user how tests are written and run here, then invoke `/atlas-tools testing` to write the answer down, so every later repair in this project reads instead of asking. No atlas → offer once, and on no, carry the answer for this run only.

**Done when** the command that runs a single test, the command that runs the full suite, and where a new test file belongs are all known and stated — or the user has declined to record them and has supplied them for this run.

## 2. Go red

For convention-only, mechanical, or content-only work, follow the
router-resolved `verification.md` rule and run the assigned existing checks; do
not manufacture red. The remaining instructions in this step apply to behavioral
defects.

Reuse the diagnosis's command, setup/fixtures, and observed failure when supplied; run it against the current tree before changing behavior. If none was supplied, construct the reproduction from the stated cause. Read the failure: it must fail *for the reason the diagnosis gives*, not for a typo, a missing import, or an unrelated breakage. A test that fails for the wrong reason is not red.

Load the installed `testing` skill and run it in building mode before writing the regression test. Turn the reproduction into a regression test at the planned seam, preserving the triggering interaction: callers, ordering, and boundaries that make the bug occur. A single-caller test cannot certify a multi-caller failure. If the seam cannot exercise the defect, stop and return that evidence to the orchestrator (or user in standalone mode); do not invent a testing architecture or substitute a shallow green test.

Where no adequate automated seam exists, alternative verification requires an explicit decision from the orchestrator within the approved contract, or the human otherwise. Carry exact steps, observed wrong behavior, expected correction, and coverage limits. A missing environment alone is not permission to waive verification.

**Done when** behavioral work has an adequate observed-red regression test or an
approved alternative with its coverage limits; nonbehavioral work has its
assigned existing checks. Keep the short redacted evidence in the repair report.

## 3. Fix, minimally

The diff contains the assigned fixes and their verification. Naming or consistency edits are allowed when explicitly assigned; do not expand them into a cleanup of neighboring code.

Genuinely high-value opportunities you notice — a shared helper the codebase is missing, a refactor that would retire a class of this defect — are **collected, not acted on**. They go in the closing report for the user to accept or drop.

**Done when** every hunk is the stated behavioral fix or its step-2 test, or an
authorized nonbehavioral change and its required checks; the collected list holds
everything deliberately not done.

## 4. Green, and stay green

Run the regression test and original reported scenario, not only a minimized reproduction; if they are the same command, run it once. Use any approved alternative with its stated limits. For a convention-only batch run its reference/lint/type checks and relevant existing tests. The parent coordinates broader suite validation once for combined repairs when required by the affected surface; workers do not each repeat it. An unexpected regression returns evidence to the orchestrator rather than being guessed away.

**Done when** the behavioral regression and original scenario, or the assigned
nonbehavioral checks, have been observed passing; otherwise owed validation is
explicitly reported.

## A wide break is a work queue

Follow the shared [wide-break work queue](../../implement/references/wide-break-work-queue.md).

## Root-cause fidelity

The fix implements the stated cause. If the code contradicts it mid-flight — the value comes from somewhere else, the boundary is not where you thought, the sibling site does not exist — that is a hard stop, whether the cause came from a plan or from your own head.

Say what contradicts what. With a plan, return to `/diagnose`; without one, state the contradiction and re-establish the cause before writing another line. Never improvise a replacement theory and keep coding: a fix built on an unstated second hypothesis is unreviewable, because the thing it claims to fix is no longer written down anywhere.

**A cause you found yourself gets no discount here.** It is easier to quietly revise a theory that lives only in your head than one written in a file, which is exactly why this stop matters more without a plan, not less.

## 5. Review, scaled to the plan

The size of the fix decides the review, and only that — task count where a plan set one, distinct sites touched where it didn't:

- **One site** — a single review gate pointed at the two things that break bug fixes: regression risk in what the diff touches, and whether the diff is minimal. Nothing further.
- **Several sites, standalone** — dependency-group review, then the single [final review and repair](../../implement/references/final-review.md). Its repair workers are delegated and cannot restart this stage.

**Done when** standalone review has run with actionable findings resolved or explicitly awaiting a human decision. Unresolved findings are not completion.

## 6. Commit

`/commit` to lint, format, stage, and commit — never `git commit` directly, exactly as `implement` closes its run.

**Done when** the behavioral fix and its test, or authorized nonbehavioral change
and its checks, are committed on the current branch with nothing unrelated.

## 7. Report

Close with the cause, applicable verification, changed files, and any collected opportunities. Record remaining findings or checks as unresolved, never as success.

**Done when** the report is delivered and every collected opportunity is named with what it would change, so the user can decide without re-reading the diff.

## Context pointers

- Fixing invalid data that reached somewhere it shouldn't? Validate at every layer it passed through — [`defense-in-depth.md`](defense-in-depth.md). The plan governs: layers the diagnosis planned for **are** the fix, and layers it did not plan for are scope creep for the collected list.
- The bug is a flaky test, or the repro needs a wait? Wait on the condition, never on a duration — [`condition-based-waiting.md`](../condition-based-waiting.md), with a worked example in [`condition-based-waiting-example.ts`](../condition-based-waiting-example.ts).

## Warning signs

- Starting from a symptom instead of a cause — no plan and no mechanism you can name.
- Revising the cause mid-fix without saying so, because nothing wrote it down.
- Dispatching a subagent without the plan path, then fielding an escalation about the failing test it was sent to write.
- Writing the fix before the test has been seen failing.
- "The test would obviously fail without this."
- A diff hunk that is neither the fix nor its test.
- A new theory of the bug appearing in your own reasoning rather than in a plan.
- Repeating the parent's broad validation in every worker, or claiming unrun checks passed.
- A standalone multi-site run omitting its final-review milestone.
- Silently treating a project as untestable.
