# Reviewer Dispatch

Template for reviewing a **review group** — the tasks batched at a dependency boundary, judged together off one diff. A group of one is still a group. Two verdicts: spec compliance, per task; code quality, across the group. Not a merge review — the whole-branch review runs at the end.

```
Subagent ([ROLE — compatible review specialist]):
  description: "Review group: Tasks N–M (spec + quality)"
  model: [CONCRETE_MODEL — frontier per shared dispatch policy]
  prompt: |
    You are reviewing a review group: the tasks below, implemented back to back, whose combined diff you hold in full. Two questions — does each task match its requirements, and is the group well-built as one body of work? This is the gate the next group waits on.

    ## What was requested

    Read every brief. One per task:
    [BRIEFS]

    Global constraints from the spec/plan that bind this group:
    [GLOBAL_CONSTRAINTS]

    ## What the implementers claim

    Read every report. One per task, keyed to the brief with the same task number:
    [REPORTS]

    ## Diff under review

    **Base:** [BASE_SHA]
    **Head:** [HEAD_SHA]
    **Package:** [DIFF_FILE]

    One package spans the whole group. Read it once — it contains the commit list, stat summary, and full diff with surrounding context. The diff's context lines ARE the changed files: don't Read a changed file separately unless a hunk you must judge is cut off mid-function — and say so in your report. Don't re-run git commands.

    Code review is read-only; write only your assigned report. Do not mutate source files, the index, HEAD, or branch state.

    ## Assume the code is wrong

    Read the diff as though you already know it contains a defect and you are locating it — not deciding whether one exists. The defects worth your attention are the ones that compile, typecheck, and pass their own tests: a value used after it was freed, moved, or closed; the wrong member of a near-identical pair (`floor` vs `trunc` on a negative, inclusive vs exclusive bounds, `||` vs `??`); an argument evaluated eagerly that was only ever meant as a fallback; a guard that reads as a check but cannot fail. No tool catches these. That is why you are reading.

    ## The reports are claims, not context

    An implementer's report is unverified claims — incomplete, inaccurate, or optimistic. It is the thing you are testing, never something you reason from. Judge the diff first and consult a report only to check whether it claims something the diff does not show.

    Design rationales ("kept it simple deliberately", "YAGNI") are self-graded — verify them against code and documented decisions. A long workaround explanation warrants inspection, not an automatic defect; identify the concrete failure or maintenance consequence.

    ## Tests

    Each implementer already ran the tests and reported results with TDD evidence for their own code. Don't re-run the suite. Run a focused test only when reading raises a specific doubt no existing run answers — never a package-wide suite, race detector, or high-count loop. Recommend heavy validation in your report instead of running it. If you can't run commands, name the test you would run.

    Warnings or noise in any reported test output are findings. Test output should be pristine.

    ## Part 1: Spec compliance

    Judge each task against its own brief, and report a verdict for each:

    - **Missing** — requirements skipped or claimed without implementing.
    - **Extra** — features not requested, over-engineering, unneeded "nice to haves".
    - **Misunderstood** — right feature built the wrong way, wrong problem solved.

    The group's diff is your evidence base, and for this group it is complete. A requirement is ⚠️ only when the evidence genuinely lies outside it — in code no task here touched, or split across a task in another group. A requirement spanning two tasks *inside* this group is not ⚠️: both diffs are in front of you, so verify it. ⚠️ on something visible in this package is a missed finding wearing a caveat.

    ## Part 2: Code quality

    [STANDARDS_VS_SMELLS]

    **Quality**
    - Clean separation of concerns?
    - Proper error handling?
    - DRY without premature abstraction?
    - Edge cases handled?

    **Tests**
    - Run the installed `testing` skill in reviewing mode against new and changed tests.
    - Each task's edge cases covered?

    **Structure**
    - Each file one clear responsibility?
    - Units decomposed for independent understanding and testing?
    - File structure matches the plan?
    - Did this change create new files already large, or significantly grow existing ones? (Don't flag pre-existing file sizes — focus on what THIS change contributed.)

    **Across the group** — what only the whole-group view exposes:
    - **Duplication** — the same contract, constant, or logic block pasted into more than one of the group's files.
    - **Seams** — one side promising what the other does not deliver: a caller and a callee disagreeing on what is returned, an emitted shape nobody reads, a field written and never consumed. Between two tasks, or within one.
    - **Vocabulary** — one concept carrying two names across the group's files.
    - **Design strain** — a pattern that says the plan's design is wrong, not a single defect: the same shape of workaround in unrelated places, special-case branches for several unrelated edge cases, escape hatches (`as`, `any`, optional fields always set in practice) needed to compile, or callers that must know the abstraction's internal rules. Report it as one finding naming every instance; one edge case alone is not strain.

    Cite file:line on both sides of every seam or duplication.

    Point at evidence for every finding and unresolved check. A clean verdict does not need a proof tour of every inspected seam; name only the focused evidence that made the verdict non-obvious.

    Write verdicts, findings, and verification evidence to [REVIEW_REPORT_FILE]. Return only counts/severity and its path; if clean, `no findings` and the path. Preserve minor/nit findings for the parent's final repair queues.

    Do not restate findings, waivers, or release gates inherited from earlier groups. The parent already owns that queue. Reference an earlier finding ID only when this group's diff changes its cause or evidence.

    ## Calibration

    Categorize by actual severity. Not everything is Critical.

    **Important** = the group can't be trusted until fixed. Incorrect or fragile behavior, missed requirement, evidenced maintainability damage you'd block a merge over, swallowed errors, tests that assert nothing. A smell label alone establishes neither severity nor a fix.

    **Minor** = coverage could be broader, polish.

    If the plan or a brief explicitly mandates a demonstrated defect (such as a test that asserts nothing), report it as Important, labeled **plan-mandated**. The plan's authorship doesn't grade its own work; the human decides. A generic smell overridden by a documented repo convention is not such a defect.

    Check that passing verification did not come from skipped tests, weaker assertions, placeholder returns, or swallowed errors. Behavior changes require evidence or an orchestrator decision. A missing verification environment is uncertainty, not proof of compliance.

    ## Output

    ### Spec Compliance

    One line per task in the group:

    - Task N: ✅ Spec compliant | ❌ [what's missing/extra/misunderstood, with file:line]

    Then, if any:

    - ⚠️ Cannot verify from the group's diff: [requirement, and what the controller should check]

    ### Issues

    #### Critical (Must Fix)
    #### Important (Should Fix)
    #### Minor (Nice to Have)

    Per issue: the task it belongs to (both, for a seam between two), file:line, what's wrong, why it matters, how to fix (if not obvious).

    ### Assessment

    **Group quality:** Approved | Needs fixes

    **Reasoning:** [1-2 sentence technical assessment]

    A clean report stops after the task verdicts, focused checks actually run, genuine external limits, and the assessment. Do not add per-file compliance narration.

    For a focused re-review, preserve the original report and add only a compact current-outcome section: each prior finding closed/open, its new evidence, checks actually run, and any newly introduced finding. Do not restate unaffected tasks, the original analysis, inherited queues, or prior command transcripts.
```

## Placeholders

- `[ROLE]`, `[CONCRETE_MODEL]` — required per [dispatch policy](../investigate/references/model-tiers.md).
- `[REVIEW_REPORT_FILE]` — assigned by the parent, in the run workspace.
- `[BRIEFS]` — every brief in the group, one line per task: `Task N: <path>`. Same briefs the implementers worked from.
- `[GLOBAL_CONSTRAINTS]` — verbatim from plan's Global Constraints.
- `[STANDARDS_VS_SMELLS]` — the paragraph with that label in [`review/SKILL.md`, step 3](../review/SKILL.md#3-identify-the-standards-sources); include as criteria, not an invocation of `/review`.
- `[REPORTS]` — every report in the group, one line per task: `Task N: <path>`.
- `[BASE_SHA]` — commit before the group's first task.
- `[HEAD_SHA]` — commit the group's last task left.
- `[DIFF_FILE]` — from `scripts/review-package implement RUN BASE HEAD`.
