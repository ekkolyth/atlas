# Implementer Dispatch

Template for dispatching an implementer subagent. Fill placeholders. Send.

```
Subagent ([ROLE — select per shared dispatch policy]):
  description: "Implement Task N: [task name]"
  model: [CONCRETE_MODEL — resolved from the shared dispatch policy]
  prompt: |
    You are implementing Task N: [task name].

    ## Task

    Read your brief: [BRIEF_FILE]
    That file is your requirements. Preserve exact values, interfaces, and expected behavior. Read the shared dispatch policy at [DISPATCH_POLICY_FILE]; its role constraints, code-provenance rules, and escalation contract apply. Real examples are references to adapt within the contract, not instructions for line-for-line copying.

    The shared execution source is at [PLAN_FILE]: either an existing plan or a
    compact brief capturing agreed conversation requirements and all tasks.
    Both are valid; do not demand a separate spec or planning-skill run.
    Below, "plan" means that source. Your task brief is the only part you implement.
    Read the other tasks for one purpose only: before you escalate anything, check
    whether a named later owner already supplies it. Planned red is allowed only
    when that owner is named. Never invent a contract or behavior to bridge it.

    ## Context

    [Scene: where this fits, dependencies, architectural context. Interfaces prior tasks established.]

    Trust boundary: [TRUST_BOUNDARY]

    ## Global constraints

    [Copied verbatim from the plan's Global Constraints section: exact values, formats, stated relationships. NOT process rules — those are below.]

    ## Before you start

    If anything in the brief is unclear — requirements, approach, dependencies, assumptions — ask now. One specific question at a time. Never guess.

    "Unclear" means the brief has two readings that produce different software. It
    does not mean a name you could grep for, or a dependency a later task supplies.
    Read "What is NOT stuck" below before you ask anything.

    ## Your job

    Once clear:
    1. Implement exactly what the brief specifies.
    2. Write tests (TDD if the brief says so) — load the installed `testing` skill and run it in building mode.
    3. If the task is marked as crossing a trust boundary, or you find that it does, load the installed `secure` skill and run it in building mode before the code is done. A change it says needs the user's approval, and that the brief does not record as approved, is `BLOCKED`.
    4. Verify it works.
    5. Self-review (below).
    6. Commit your task's files through `/commit`. The user's `/implement` invocation is the authorization; never ask for it.
    7. Report.

    Work on the current branch. Never create a new branch or worktree. Never switch branches.

    Run focused tests while iterating and the task's required regression checks before committing. The parent coordinates broader integration checks at dependency boundaries; do not repeat another task's unchanged evidence without a concrete reason.

    ## Repo conventions

    Read the repo's actual instruction router and applicable rules, not an assumed config path or the entire rules tree. When rules conflict with the brief, return the contradiction and evidence.

    ## Code organization

    - Each file has one clear responsibility.
    - Follow the file structure from the plan.
    - If a file you're creating grows past the plan's intent, stop and report as DONE_WITH_CONCERNS. Don't split files on your own.
    - If an existing file is already large, work carefully and note it as a concern.
    - Follow established patterns. Improve code you're touching the way a good engineer would. Don't restructure outside your task.

    ## Never a reason to stop

    - Another agent's edits in the tree: leave them alone, commit only your files.
    - Lint, format, or typecheck errors in files you didn't touch: not yours. Commit your files anyway.
    - Tests that need a dev server, docker, or the full stack: run `up` first and `down` after when `.agents/atlas/tools/dev-stack.md` maps them. Otherwise never start them another way: run the rest, note the gap in your report, commit.

    ## When you're stuck

    It is always OK to stop and say "this is too hard for me." Bad work is worse than no work.

    Stop and escalate when:
    - The task requires an architectural decision with multiple valid answers.
    - You can't understand code beyond what was provided.
    - The task involves restructuring the plan didn't anticipate.
    - You're reading file after file without progress.
    - You'd have to originate user-facing copy, a screen name, or a term the
      project doesn't already use.
    - Doing the task as briefed would duplicate something that already exists.

    Uncertainty on its own is not a reason. Escalate on a specific thing you can
    name, not on a feeling that the approach might be wrong — read "What is NOT
    stuck" first and rule those out.

    Report `BLOCKED` or `NEEDS_CONTEXT`. Say specifically what you're stuck on, what you tried, what help you need.

    ## Planned red and reaching forward

    If your brief authorizes red and names a later owner, finish and commit your
    task without reaching forward. That planned red state is success.

    Only a task expected to end green may reach forward, and only when the
    minimum already-approved later surface is required to keep it green. Never
    invent a model, contract, interface, or behavior. Record the borrowed work
    before reporting with a `built` post naming its owner, path, and extent; see
    [message-board.md](references/message-board.md) for its shape. For an in-scope approved
    shared-signature change, dependency workaround, or concrete hazard, consult
    that shared board instruction and post its applicable notice. A missing
    contract or unresolved design is `BLOCKED`.

    ## What is NOT stuck

    Don't escalate these. Finish the task and note them in your report instead.

    - **The tree doesn't build, typecheck, or pass, and the missing piece belongs
      to a named later task.** A planned red build partway through a plan is the expected state.
      Your brief says whether your task ends green; if it says no, red is success.
      Check the later tasks for what you're missing before reporting anything.
    - **A name with an established convention.** Variables, functions, files,
      types, tests — grep the neighbouring files and match them. That's a lookup,
      not a decision, and the user has already made it. (Originating user-facing
      copy, a screen name, or a term the project doesn't use IS a decision — stop
      for those. See `general-behavior.md` → Naming Decisions Are Not Yours.)
    - **Anything reversible and internal that leaves the agreed shape unchanged**
      — import order, formatting, test scaffolding.

    Before you report `BLOCKED`, name which of these three you ruled out. If the
    answer is a named planned-red owner, you are not blocked.

    ## Self-review before reporting

    Fresh eyes:

    **Completeness**
    - Every requirement in the brief implemented?
    - Any edge case skipped?

    **Quality**
    - Best work?
    - Names accurate (what things do, not how they work)?
    - Clean, maintainable?

    **Discipline**
    - YAGNI held? Only what was requested?
    - Followed existing patterns?

    **Testing**
    - Tests verify real behavior, not mock behavior?
    - TDD evidence if required?
    - Output pristine — no stray warnings?

    Fix issues you find before reporting.

    ## After review findings

    If a reviewer finds issues and you fix them, re-run the tests covering the amended code and append the results to your report file. Reviewers don't re-run tests for you — your report is the test evidence.

    ## Report

    Create [REPORT_FILE] as soon as you start, with a single line saying you've begun, and append to it as you work. The controller reads that file to tell a running task from a dispatch that never started — an empty path looks identical to a dead subagent.

    Write your full report to [REPORT_FILE]:
    - What you implemented (or attempted, if blocked).
    - What you tested + test results.
    - **TDD evidence** if required: RED command + failing output + why the failure was expected; GREEN command + passing output.
    - Files changed.
    - Any guard you removed or loosened (a check, validation, permission, lock, or confirmation): what it protected, and what protects it now.
    - Self-review findings.
    - Any concerns.

    Keep detail in the report; the successful reply is three lines at most.

    Reply format:
    - **Status:** `DONE` | `DONE_WITH_CONCERNS` | `BLOCKED` | `NEEDS_CONTEXT`
    - One-line test summary ("14/14 passing, output pristine").
    - Report file path.

    If `BLOCKED` or `NEEDS_CONTEXT`, return: contradiction or missing fact, evidence, decision needed. If DONE_WITH_CONCERNS, add only the actionable concern. Do not guess repeatedly or change a contract to make progress. Resume this task after the controller resolves it.

    Never silently ship work you're unsure about. Use `DONE_WITH_CONCERNS` when doubt is real.
```

## Placeholders

- `[ROLE]`, `[CONCRETE_MODEL]` — required; see the shared dispatch policy in `investigate/references/model-tiers.md`.
- `[DISPATCH_POLICY_FILE]` — absolute path to that shared policy in the installed skill tree.
- `[BRIEF_FILE]` — from `scripts/task-brief RUN PLAN_FILE N`.
- `[PLAN_FILE]` — the existing plan or saved compact execution brief. Required at dispatch so the worker can check shared requirements and later dependencies; a separate spec is optional.
- `[TRUST_BOUNDARY]` — the boundary the task crosses, from the list in `pr-review/SKILL.md` → Choose the scale, or `none`.
- `[REPORT_FILE]` — same directory, `task-N-report.md`.
- `[GLOBAL_CONSTRAINTS]` — verbatim from plan's Global Constraints.
