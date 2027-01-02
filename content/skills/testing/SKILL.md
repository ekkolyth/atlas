---
name: testing
description: "[atlas] use when writing, changing, or reviewing a test — assertions, mocks, contract samples, regressions, skips"
---

# Testing

Checks for a test while it is written, so the defects `testing-audit` hunts for never land. The steps are the same in both modes:

- **Building** — you are writing or changing a test. Run the steps before the test is done, and fix every failure.
- **Reviewing** — you are judging a diff's tests, such as `implement`'s reviewer or `pr-review`. Run the steps against the diff, report what fails, and edit nothing.

The eight failure mechanisms, T1–T8, are defined once in [references/mechanisms.md](references/mechanisms.md). The router-resolved `verification.md` rule owns the testing philosophy, `contract-first.md` owns boundary proof, the language testing rule owns conventions, and the atlas `tools/` entry for testing owns the commands. Read the ones that apply. This skill applies them. The one procedure it owns is the committed sample, in [references/committed-sample.md](references/committed-sample.md).

## 1. Name the contract and the run path

Read the subject and its callers. State the observable behavior the test protects and the failure it guards against, one line each.

Read the atlas testing entry and the language testing rule, and name the command that runs this file. Open the runner or compiler config that command uses and confirm it includes the file. A type-level assertion needs a typecheck path; a runner that strips types never checks it (T3).

No recorded command or runner → in a delegated run, return that gap to the parent and stop. Otherwise ask the user, then record the answer with `/atlas-init tools testing`. No atlas → offer once to scaffold one; on no, carry the answer for this run only.

**Done when** the behavior, the guarded failure, and the command that runs or typechecks this file are stated, and its config is confirmed to include the file.

## 2. Pick the seam

- Prefer a real dependency to a mock, per `verification.md` and the language rule.
- When code elsewhere in the repo produces the payload the subject consumes, take the payload from that boundary's shared definition, per `contract-first.md` Part 2 (T2). Where the project keeps committed samples for that kind of boundary, or the human picked one, follow [references/committed-sample.md](references/committed-sample.md).
- For a regression, choose the seam that keeps the trigger: the caller, ordering, state, serialization, or boundary that makes the defect happen (T4).
- Control clocks, randomness, globals, and shared fixtures, and reset them between tests (T7).
- Use the shared test helpers the project's local rules name instead of redeclaring them.

No seam can exercise the behavior → stop and return the limit as a decision for the orchestrator or the user. Don't invent a testing architecture, and don't settle for a shallower test that goes green.

**Done when** the seam is chosen with a one-line reason, or the limit has been returned.

## 3. Check the assertions against the mechanisms

Open [references/mechanisms.md](references/mechanisms.md) and run the writer's check for each of T1–T8 against every test in scope. The check most often skipped is T1: name one concrete wrong implementation each assertion rejects. Step 4 uses it.

**Done when** each mechanism's check passes, or is recorded as a failure with the test's `path:line`.

## 4. Watch it fail, then pass

Run the test through the step 1 command. A red counts only when it fails for the stated reason — not a typo, a missing import, or an unrelated break.

- **TDD** — the red comes before the change.
- **Behavior that already exists** — save the subject's pre-break state first (its `git diff -- <subject>` output or a copy of the file), then apply the wrong implementation named in step 3 to the subject file, run the test, and watch it go red. Undo the break by editing the file back, never with `git checkout` or `git restore`, and compare the subject against the saved state. A test that stays green under the break fails T1: fix the assertion and repeat.
- **Reviewing** — don't edit; don't re-run the suite — the caller's rules govern any focused run. Check the writer's reported red and green. When the caller supplies the writer's report (for example `implement`'s reviewer or a repair parent), a behavioral test with no observed red is a T5 failure. With no writer report, a missing red is an open question.
- **Needs a server, a container, or the full stack** — follow the repo's rules on starting servers and containers. When the test isn't run, record the gap; the test is not verified.

Then run it green through the same command.

**Done when** a red for the stated reason and a green are both observed through the step 1 command, or the gap is recorded.

## 5. Fix or report

A failure is a finding only when you can name the wrong implementation the test accepts, the valid refactor it rejects, or the run path that never executes it.

- **Building** — fix every failure before the test is done. Report the observed red (for TDD, the red before the change; for existing behavior, the red under the break), and the green command and its result.
- **Reviewing** — report each failure in the caller's finding format, with its T-ID, the test's `path:line`, and that wrong implementation, refactor, or run path. With the writer's report supplied, a behavioral test with no observed red is a T5 failure (step 4); with no writer report, that and any other missing evidence is an open question.

**Done when** every failure is fixed or reported, and in Building mode the subject file carries no leftover break.
