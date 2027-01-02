---
name: pr-review
description: "[atlas] use when a PR or branch needs adversarial review against its merge base — severity-ranked findings plus per-finding fix prompts"
---

Review a PR or branch against the code it will merge into. Findings come back ranked by severity, each with a fix prompt ready to hand to another agent.

Two review stances, kept apart by a neutral evidence-curation step:

- **Hunters assume the code is wrong.** One per dimension in parallel, or one combined hunter on a small diff. Their job is recall.
- **The curator scopes evidence.** It turns each merged serious finding into the smallest safe diff package. It does not judge the finding.
- **The verifier assumes the finding is wrong.** It tries to disprove each serious claim before you ever see it. Its job is precision.

A reviewer asked to do both at once does neither: hunting rewards suspicion, verifying punishes it. Run them as separate agents with opposite instructions and you get a list you can act on instead of a list you learn to ignore.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

`pr-review` fixes nothing. The only code it writes is a verifier's failing test (step 6). The fix prompts are the deliverable; a separate agent runs them.

Use the [dispatch policy](../research/references/model-tiers.md): `frontier` models for this review's hunters and verifiers; one `mid` compatible Code Reviewer curates verifier evidence on large diffs. When called by `/implement`, run once for the completed implementation; the parent owns the milestone and [repair routing](../implement/references/final-review.md). It does not call another whole-branch review after repairs. A standalone user invocation remains available.

Assign a report directory before dispatch, using the parent's run folder when supplied or a `pr-review/<run>/` folder per the [logs layout](../atlas-log/references/logs.md) otherwise, whose path `../atlas-log/scripts/workspace pr-review <run>` prints. Save each hunter, curator manifest, scoped package, and verifier result there. Resume missing stages from those files after interruption; don't repeat finished work. Subagents return compact counts/status and paths; the human-facing report remains step 7's deliverable.

## 1. Resolve the target and the base

Take a PR number, a PR URL, a branch name, or nothing (meaning the current branch).

**PR** — read the base branch off the PR rather than assuming: `gh pr view <n> --json baseRefName,headRefName,title,body`. On a non-GitHub host use its equivalent CLI; if none is available, ask for the base branch.

**Branch** — the base is the branch it will merge into. Use the parent's pinned target, the argument, the base the atlas entry `tools/branch-policy.md` gives this branch ([the entry format](../atlas-init/references/entry-format.md#base-for-a-branch) says how to find it), or the repo's confirmed default integration branch. A feature branch's tracking upstream is not necessarily its merge target. Say which source supplied the base; ask if ambiguous.

Then, once:

```sh
git fetch                                  # the base moves; a stale base invents findings
git diff <base>...HEAD                     # three-dot: against the merge base, not the base tip
git log <base>..HEAD --oneline
git diff <base>...HEAD --name-only
```

Three-dot is not a preference. Two-dot diffs against the base's current tip, so every commit landing on the base since this branch forked shows up as the branch's work.

Resolve base and head to SHAs once and pass those immutable values to every hunter and verifier. When the parent supplies pinned SHAs, preserve them; fetching must not silently change the review snapshot. Capture one shared diff package rather than having every agent rerun discovery. Uncommitted changes are not reviewed by this diff; report them as outside the snapshot.

### Choose the scale

Decide once, from the pinned diff, before any hunter is dispatched. A parent-supplied scale or a user override governs; otherwise:

- **Small** — under ~1,000 changed lines, one app or package, and no persisted schema, migration, or wire-contract change.
- **Standard** — everything else.

Separately, the diff crosses a **trust boundary** when it changes authentication or authorization, secrets, env or deploy/CI configuration, parsing of input from outside the process, file paths, input to SQL, shell, or another interpreter, or outbound URLs and redirects. A trust boundary adds the security hunter at either scale; without one, no security hunter runs.

State the call to the user in one line before dispatch — `scale: small (228 lines, web only, no trust boundary) → 1 hunter` — and record it at the top of the final report. A delegated run puts the line in its return for the parent to echo.

**Done when** the base is named and resolved, the diff is non-empty, the commit list is captured, and the scale and trust-boundary call is stated — or an empty diff or bad ref has been reported and the run stopped rather than fanned out to hunters.

## 2. Gather what the hunters need

- **atlas digest** — invoke `/atlas-recall` with the PR title (or first commit subject) as the query and the changed-file list as `--files`. Skip silently if the repo has no atlas.
- **Standards sources** — the repo's rules directory, its always-on instruction file, `CONTRIBUTING.md`, `CODING_STANDARDS.md`, whichever exist.
- **Intent** — the PR body, and any issue it closes (`gh issue view <n>`). This is what the change *claims* to do. It is context for judging scope creep, never a defense of the code.

Where the PR or its branch names a ticket, `general-behavior.md` → Tickets applies: link the PR to it if nothing has already, and move it to the review-flavoured `started` status where the board has one. Reviewing is not completing — never set a completed status here.

**Done when** each of the three is in hand or confirmed absent, and any ticket the PR names is linked and moved.

## 3. Hunt — one hunter per dimension

All hunters run at `frontier`; resolve actual role names through the host catalog and shared policy.

- **Standard:** correctness → compatible Code Reviewer; standards → compatible Code Reviewer; design/reuse → compatible Software Architect.
- **Small:** one compatible Code Reviewer takes the correctness, standards, and design/reuse briefs together and tags each finding with its dimension.
- **Trust boundary, either scale:** add security → compatible Application Security Engineer.

Schedule within available concurrency, in waves if necessary. Each hunter owns one report file.

Every hunter gets: the pinned diff package from step 1, relevant standards, spec/requirements evidence when available, atlas digest, its report path, the Standards versus smells paragraph from [`review/SKILL.md`, step 3](../review/SKILL.md#3-identify-the-standards-sources) as criteria (not another review invocation), and this framing verbatim —

> Assume the code is wrong. Your job is to find where. Read the diff as though you already know it contains a defect and you are locating it, not deciding whether one exists. Report only what you can point at: every finding carries `path/to/file:42` and states the concrete failure — the input, state, or sequence that makes it go wrong. A finding you cannot make fail is a comment, not a finding; drop it.
>
> Severity, and be honest about it — most findings are not Critical:
> - **Critical** — data loss, a security hole, a crash on a reachable path, or corruption. Merging this hurts someone.
> - **Important** — wrong behaviour on a real input, a missed requirement, or damage a maintainer would block a merge over. Also a hard violation of a written rule or of an atlas `decision` or `constraint`, and a weak test you have proven weak.
> - **Minor** — narrow edge case, thin coverage, an unproven weak test, a judgement call, a real but low-cost improvement.
> - **Nit** — style and polish. No behaviour rides on it and no written rule covers it.
>
> Label a finding **pre-existing** when the diff does not change the code it cites. It counts against the change only when the change makes the defect reachable or worse, for example by removing the guard that hid it. Rate it like any other finding and say which of the two it is and what in the diff causes it. Put every other pre-existing defect under a separate `Pre-existing` heading in your report file, one line each with its `path/to/file:42`, and give it no severity.
>
> Skip anything a linter or type checker already catches. Write findings only to your report file; return compact counts and its path, or `no findings` plus the path.

Then one dimension brief each:

**Correctness** — logic errors, unhandled edges, error paths that swallow or mislabel, race conditions and ordering, resource lifetime, off-by-one, wrong comparison or rounding, sync/async boundaries.

Hunt specifically for **bugs that compile cleanly** — the class no tool catches, which is the entire reason you are reading this diff:

- A value freed, moved, closed, or reassigned before an async callback or deferred handler reads it.
- The wrong member of a near-identical pair: `floor` vs `trunc` on negatives, `>=` vs `>`, inclusive vs exclusive bounds, `||` vs `??`.
- Eager evaluation where lazy was needed — an argument computed and thrown away, or one that throws while computing a fallback that was never going to be used.
- A guard that reads as a check but cannot fail.

**Security** — injection at any interpreter boundary, authz checks missing or applied after the effect, secrets in code, logs, or errors, unvalidated input crossing a trust boundary, unsafe deserialization, SSRF, path traversal, tokens or PII in a URL or a log line. Load the installed `secure` skill first and run its steps against the diff in reviewing mode; its findings use the framing and severity above.

**Standards** — the diff against the repo's own documented rules and the atlas `decision` and `constraint` entries. Cite the rule, file and line. Separate a hard violation from a judgement call and say which: a hard violation is Important, a judgement call is Minor. Include evidenced naming and consistency violations; tag their category for the parent's separate repair queue. Do not invent cosmetic preferences. For nonbehavioral findings, a concrete convention violation replaces a failing runtime input. Load the installed `testing` skill and run it in reviewing mode against changed tests. A weak test, one that passes with the behaviour it guards removed, is Important when you prove it by naming the line or condition that can be removed with the suite still green. Without that proof it is Minor.

**Design and reuse** — something hand-built that the project's framework already provides; a helper, component, type, or constant rebuilt when one already exists; copy-pasted logic; a boundary that forces consumers to read internals; a file that has outgrown one responsibility because of this diff. Inspect elaborate workaround explanations for concrete failure or maintenance consequences; length alone proves no defect. Rebuilding something that already exists is a hard violation of `reuse-before-building.md`, so Important, when you name the existing one and its path. Hand-building what the framework provides without the approval that rule requires, recorded in the spec, the plan, or the atlas, is the same violation, Important when you name the framework feature and where its documentation covers it. Copies introduced inside the change itself are Minor. Apply the supplied standards-versus-smells criteria before turning a design concern into a finding or fix.

Across dimensions, examine whether green checks came from disabled tests, weakened assertions, placeholder results, or swallowed errors. These changes require evidence of intended behavior. Use the router-resolved `contract-first.md` and `verification.md` rules for the approved contract and testing standards; review their application, not textual similarity or a copied policy. Supply the spec as requirements evidence without adopting the implementer's rationale as a defense.

**Done when** every dispatched hunter has saved its report, each finding citing a concrete failure or convention violation, with pre-existing defects the change does not affect listed apart from the findings.

## 4. Merge and rank

Dedupe by defect and mechanism, not merely line: two independent defects can share a line, and one defect can span files. Preserve dimensions and distinct evidence. Sort Critical → Important → Minor → Nit; within a tier, by file. Keep the hunters' `Pre-existing` lists out of the ranking: dedupe them into one separate list, which skips steps 5 and 6.

Write that merged finding index into the assigned final report before curation. Step 7 completes the same file with verdicts and fix prompts; do not create a second merged-findings artifact.

**Never re-rank to flatten the list.** A hunter that found one Critical and nothing else has done its job — a dimension is not obliged to produce findings, and a quiet security agent is a result, not a failure.

**Done when** every finding is deduped, severity-ranked, and traceable to the dimension that raised it.

## 5. Curate serious-finding evidence

When Critical or Important findings remain after deduplication and the diff is ~1,000 changed lines or more, dispatch one fresh compatible Code Reviewer at `mid` as the evidence curator. Give it the pinned full diff package, the serious-finding entries in the assigned final report, changed-file list, intent, and a manifest path. No serious findings, or a smaller diff → skip this step; verifiers read the full package.

For each serious finding, the curator selects every changed file needed to test the claimed mechanism: cited files plus relevant changed callers, callees, contracts, and tests. It then calls [`../implement/scripts/review-package`](../implement/scripts/review-package) as `review-package pr-review <run> <base> <head> <outfile> -- <paths>`: `pr-review` and the pr-review run's `<run>` (the run whose folder the assignment above names), then the pinned base/head, a finding-specific output path, `--`, and those repo-relative paths. One finding gets one scoped package; deduplicated findings sharing a mechanism may share one package.

The manifest records finding ID → package path → included paths → why each path is relevant → full diff fallback path. Keep the finding verbatim by reference to the merged report; do not rewrite it into a new argument. The curator does not verify, re-rank, propose a fix, or exclude unchanged surrounding code from the verifier's investigation.

Safety beats a small package. If the mechanism crosses most of the change, a generated file obscures ownership, or the curator cannot bound the relevant changed files with evidence, assign the full package and say why. The goal is to remove irrelevant diff ingestion, not manufacture confidence from a narrow slice.

The curator writes the manifest at startup and returns only its path plus package count. If it fails, the parent may retry once with the same inputs; otherwise use the full package and record that curation failed rather than skipping verification.

**Done when** every serious finding has a scoped package or an explicit evidence-backed full-package fallback, all pinned to the same base/head — or curation was skipped under the size rule.

## 6. Verify — assume the finding is wrong

Every **Critical** and **Important** finding goes to a fresh compatible verifier at `frontier`, within host concurrency limits. Minor and Nit skip this round but still need sufficient evidence to become repair tasks; unresolved preferences are not instructions to guess.

The verifier gets the finding, its curator manifest entry and scoped diff package when curated, the full-package path, **and the PR body and intent from step 2**. It is testing a specific claim, so it needs to know what the change was trying to do. The hunters were denied that on purpose; the verifier is where it belongs.

> Assume this finding is wrong and try to prove it. Read the surrounding code — not just the diff — and answer one question: is there an input, state, or call sequence that actually makes this fail? Look for what would make it a false positive: a guard upstream, a caller that cannot pass that value, a framework guarantee, an invariant held elsewhere, a test already covering it. For a rule violation, ask instead whether the rule says what the finding claims and applies here. For a weak test, ask whether the suite really stays green with the named line or condition removed.
>
> When the checkout is at the pinned head and the repo's tests that need no services can reach the defect, write a failing test for it and run it. Put the test in a new file beside the existing tests, named so no other verifier's test collides with it, and never edit an existing file. It counts only when it fails for the reason the finding gives. To check a weak test by removing a line, remove it in a copy outside the repo, or judge by reading. Afterwards, move the file to the report directory with `.txt` added to its name, so the tree is as you found it and no test runner collects the saved copy. Record the path it ran from, the command, and the failing output. Follow the repo's rules on starting servers and containers.
>
> Start with the scoped package when one exists and inspect unchanged surrounding code directly. Open the full diff only when the claimed mechanism escapes the curated paths, another changed file may supply an invariant, or the package appears incorrectly narrow; record that fallback in the verifier report.
>
> Return `CONFIRMED` with the concrete failing case or convention violation; `REFUTED` with counterevidence showing the claim is wrong; or `NEEDS_EVIDENCE` with the missing fact/check and why it prevents a verdict. Failure to reproduce or an unavailable environment is not refutation. Where real but milder than claimed, confirm at the lower severity and explain. With every verdict, record its basis: `run` when you ran something that shows it, naming the command, or `reading` when it rests on the code alone. A finding confirmed by reading is still confirmed. Do not fix anything. Write verdict and evidence to the assigned report file.

`REFUTED` findings move to a short counterevidence section without fix prompts. `NEEDS_EVIDENCE` findings remain unresolved with provisional severity and the missing check; the parent routes serious ones to `frontier` judgment, then the human if needed. Never report them as cleared. Interpret legacy `UNCONFIRMED` reports from evidence: map to REFUTED only with counterevidence, otherwise NEEDS_EVIDENCE.

**Done when** each serious finding has a saved verdict with its basis, no verifier's test file is left in the tree, and unresolved evidence is distinguished from refutation and routed onward.

## 7. Report, and write the fix prompts

Findings first, ranked, one block each:

```
### [Critical] <one line — the defect, not the fix>
`path/to/file.ts:42` · correctness · confirmed by <run | reading>
<what fails, and the input or sequence that makes it fail>
```

A Minor or Nit finding that skipped step 6 says `not verified` there instead. A pre-existing defect the change makes reachable or worse adds `· pre-existing` to that line and says which.

After the ranked findings, list the other pre-existing defects under `### Pre-existing, not caused by this change`, one line each with file and line. They were not verified, they get no fix prompt, and they are not repair tasks for this change. Omit the heading when there are none.

Then one fix prompt per actionable finding (confirmed serious findings and evidenced Minor/Nit findings), each self-contained enough for a delegated `/repair` worker. These are repair inputs, not instructions to spawn one worker per finding; the parent batches them through its routing table. Minor and Nit prompts are routed like the rest; only a decision in the [plan, as `pr-feedback` defines it](../pr-feedback/SKILL.md#3-judge-each-finding-against-the-plan), leaves one unfixed. When a solution needs a decision, including a subjective smell or naming preference, report that decision instead of inventing fix instructions. Carry any already-run reproduction command, setup references, and short redacted result into the prompt by reference; identify unrun verification as proposed, not observed.

```
### Fix prompt — [Critical] <same one-liner>

Fix one defect. Do not fix anything else in the file.

**File:** `path/to/file.ts:42`
**Defect:** <what is wrong>
**Fails when:** <the concrete case>
**Expected:** <the behaviour it should have>
**Verify:** <the verifier's failing test: its saved `.txt` path, the original path to restore it to, and the command; else the command or test proving it, or: write a failing test first>

Change only what this defect requires. Follow the conventions in the
surrounding file. If the fix needs a design decision or exceeds its assigned
scope, return the contradiction, evidence, and decision needed to the orchestrator.
```

A prompt that names no file, or whose "fails when" restates the summary, is not finished.

**Two prompts can land in the same file.** Where that happens, say so on both — name the sibling finding and its line — so whoever runs them sequences them instead of stacking two agents on one file.

Close with one line: counts per severity, refuted count, needs-evidence count, and pre-existing count. When no findings, unresolved checks, or pre-existing defects remain, `no findings` suffices.

**Done when** every actionable finding has a prompt or an explicit decision needed, prompts sharing a file are cross-referenced, and unresolved evidence is visible. For parent-invoked runs, write this entire deliverable to the assigned final report and return only counts/status and path; do not paste it into the parent's context.

## Red flags

- Two-dot diff, or a base taken on assumption instead of read from the PR.
- Reviewing without `git fetch` — findings against a base that moved.
- Dispatching hunters before the scale and trust-boundary call.
- One agent running several dimensions on a standard-scale diff, or hunting and verifying in one pass.
- Giving a hunter the PR body as justification, rather than as scope-creep context.
- Asking the curator to decide whether a finding is valid or how to fix it.
- Giving every verifier the full diff by default after scoped packages were successfully created.
- Treating a scoped package as proof that no relevant context exists elsewhere.
- Shipping an unverified Critical.
- Counting a pre-existing defect against a change that neither exposes nor worsens it.
- Reporting a finding confirmed by reading as though something was run.
- Padding a quiet dimension so every agent returns something.
- Fixing anything. This skill reviews and hands off; it does not repair.
