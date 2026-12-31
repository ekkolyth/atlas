---
name: implement
description: "[atlas] use when building agreed work from artifacts or conversation — one subagent per task, review-gated"
disable-model-invocation: true
---

Build agreed work from written artifacts or settled conversation context. You orchestrate, and your context is for the plan, the ledger, and decisions: hand a task to a fresh subagent when doing it would fill that context with reading and edits the rest of the run doesn't need. Do a task inline when it is small and bounded — a few lines in files you already hold — and dispatching would cost more than the work.

This is the feature lane. A **fix-shaped plan** — one derived from a root cause rather than from a spec — belongs to `/repair`.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

## Entry — resolve the execution source

Two entry paths feed the same workflow:

- **Artifacts supplied:** read the feature plan and its spec when available, per [the artifact contract](../investigate/references/artifacts.md). Reuse them; do not rewrite sufficient artifacts. Missing requirements may be supplied by settled conversation context, not guessed.
- **Conversation supplied:** recover the agreed outcome, exclusions, and constraints; inspect the affected code and applicable patterns. The orchestrator prepares a compact execution brief at `<workspace>/execution.md` using the logs isolation rules below. No prerequisite `/spec` or `/blueprint` invocation, separate spec, transcript dump, or reapproval of settled decisions.

The compact brief contains the agreed requirements and their source (existing artifact references or a concise record of the user's decisions), a `## Global Constraints` section, and ordered `## Task N: <name>` sections. Each task names its owned files, dependencies and interfaces, acceptance/verification criteria, applicable inspected patterns, whether it crosses a trust boundary (the list under [pr-review → Choose the scale](../pr-review/SKILL.md#choose-the-scale)) and which one, and whether it ends green; if not, name the later task supplying the missing piece. Behavioral changes use test-first steps; convention/content-only work names appropriate checks instead of a manufactured failing test. Record the `contract-first.md` Part 1 step 5 checks before dispatching the behavior that depends on them. One task is enough for bounded work. Follow the shared dispatch policy's evidence requirements; concise does not mean leaving workers to design the change.

The readiness gate is **settled requirements, an executable assignment, and any
model agreement required by the router-resolved `contract-first.md` rule**, not
pre-existing files. Record and reuse that agreement per the rule's Part 1. Resolve implementation facts from inspected
code. Ask only about missing or contradictory decisions that change behavior,
architecture, scope, or a required contract; never turn an unanswered question
into an approved requirement. Read supplied artifacts even when using
conversation context; do not bypass a conflict by switching entry paths. On
resume, recover the saved source and ledger before reconstructing anything from
chat.

Below, **plan** and `PLAN_FILE` mean the selected execution source: the existing feature plan or this compact brief. Its path is required at dispatch, not as user-provided input. Use it for task extraction, dependencies, constraints, and review; preserve the same model tiers and gates on both paths. Where there is no separate spec, pass its recorded requirements as the final review's spec evidence.

**Done when** the execution source is saved and read, every task has a bounded assignment and verification, required model/contract evidence is passing before dependent behavior, and no material decision remains silently assumed — or the specific unresolved decision has been returned to the user before dispatch.

## 0. Preflight — consult atlas

Before dispatching Task 1, invoke `/atlas-recall` with a one-line query (project + feature) and `--files` set to the union of file paths across all tasks in the plan, best-effort from what the plan names.

Attach the returned digest to every downstream subagent dispatch as part of the Global Constraints block passed to `implementer.md` and the final review. The digest names the tools, decisions, pitfalls, constraints, and vocabulary the work must respect.

If no atlas exists, skip Preflight silently and continue — atlas is optional.

Then read the [message board](references/message-board.md) — `scripts/message-board` prints its directory. Earlier runs leave notices there about what they built, needed, changed, or tripped over. Fold anything touching this plan's files into the same constraints block; a `built` post naming a helper Task 4 was about to write is worth more than anything else you will read this run, and worth nothing if it never reaches Task 4.

**Done when** the digest and the board's relevant posts are in hand and attached to the constraints block, or the absence of an atlas has been established.

## Working from a ticket

Where the plan or the user names a ticket, `general-behavior.md` → Tickets applies for the whole run: move it to a `started` status before Task 1, link the PR to it if one is opened, and never mark it complete. Resolve statuses by kind, not by name.

No ticket in play → nothing to do here.

## Logs isolation

The workspace is a run folder in the [logs layout](../atlas-log/references/logs.md): `.agents/logs/implement/<run>/`, where `<run>` is `YYYY-MM-DD-<slug>`, or `YYYY-MM-DD-<TICKET>-<slug>` when the plan or the user names a ticket. The date is the day the run starts. An artifact-backed run takes its slug from the plan filename with any leading date and the `.md` stripped: a plan at `…/2026-07-09-foo-plan.md` → `foo-plan`. A conversation-backed run uses the agreed work's short name, not `execution`. Before creating either workspace, look for an existing `implement/*-<slug>/` run under any date and check whether its saved source and ledger belong to this work: resume that run, keeping its original date, if so; otherwise choose an unused slug suffix without overwriting it. Compute `<run>` once and pass it as `RUN` to every sub-script; `../atlas-log/scripts/workspace implement RUN` creates the directory and prints its path.

All logs artifacts (execution brief when needed, task briefs, reports, review packages, ledger) live in that run folder, anchored to the current git root by the scripts. Skills this run calls, such as `/pr-review` and `/repair`, write into the same folder. This path is independent of the repo's config directory; standalone specs/plans retain their artifact-contract locations. Record the selected execution-source path in the ledger once. Resume via that path and ledger, not a fresh summary or a newly dated workspace.

Every logs-writing script takes `RUN` and fails hard when it is missing or off the layout. `review-package` takes `SKILL` before it.

## Shape

Read the shared [dispatch policy](../investigate/references/model-tiers.md): explicit compatible role and concrete model on every dispatch, `mid` implementation, `frontier` final review. Use its brief, return, escalation, and sparse codebase-decision contracts.

The run has one review: the final review under [Finish](#finish). Tasks are not reviewed one by one or in groups.

Per task, in plan order:

1. **Brief** — `scripts/task-brief RUN PLAN_FILE N`. Prints the brief file path.
2. **Check the board for this task, then dispatch implementer** ([implementer.md](implementer.md)) with the task brief path, **the execution-source path as `PLAN_FILE`**, the report path (`<workspace>/task-N-report.md`), the trust-boundary mark, and any interface facts prior tasks established. The shared source lets a worker distinguish a dependency a later task supplies from an actual contradiction. Conversation-backed work uses the same dispatch, never inherited chat as a substitute. An existing plan that carries no trust-boundary mark gets one here, from the same list. A task small enough to do inline follows the same brief, runs the `secure` skill in building mode when it crosses a trust boundary, and commits through `/commit` the same way.
3. **Handle status.** `DONE` → next task. `DONE_WITH_CONCERNS` → resolve correctness concerns. `NEEDS_CONTEXT` → provide evidence and resume the same worker when supported. `BLOCKED` → use the shared escalation contract; no speculative retries. Preserve minor concerns in the task report for the final repair queues.

   A `built` post naming this task as its `owner` means part of it is already in the tree. Put that in the dispatch — what was taken, how far it got, where it is — or the subagent rebuilds work that exists and the final review inherits two implementations to reconcile.

   **No reply:** inspect report progress and host status before deciding the dispatch failed. Do not duplicate a running worker or treat a partial report as completion. Use the shared dispatch policy's fallback.
4. **Verify and mark ledger.** Run the task's required checks, and broader integration tests when its interfaces warrant them. A required check that needs a dev server, docker, or the full stack follows [Continuous](#continuous). Reuse unchanged evidence; do not repeat a suite for each worker. Append `Task N: complete (<sha7>)`.

**Done when** every task in the plan carries a ledger line.

## Your own output

You orchestrate. The subagents do the work and write it down — so **your text is
not where the work appears.** Per dispatch you emit at most one line: the task
number, the status the subagent returned, and nothing else.

Never emit:

- A recap of what a subagent did. Its report file holds that, and the user can
  open it.
- The files it touched, the diff, or any code. The tool output already showed
  this; repeating it doubles the context for zero information.
- A narration of what you're about to dispatch. Dispatch it.
- A per-task summary or a running tally. The ledger is the
  record — that's what it's for.

At the end of the run: what shipped, what's open, where the ledger is. Not a
tour of the tasks.

A controller that produces more text than its subagents has inverted the skill.
The whole point of farming out is that the work — and its narration — happens
somewhere other than this context window.

## A wide break is a work queue

Follow the shared [wide-break work queue](references/wide-break-work-queue.md).

## A fresh subagent per dispatched task

Each dispatched task gets its own fresh subagent, carrying that task, the interfaces it touches, and the global constraints. Nothing else — no accumulated summary of what earlier tasks did, no running narrative of the session. Prior work reaches a later task as an interface fact or not at all.

## Continuous

Do not check in between tasks. "Should I continue?" wastes the user's time. Only stop for:

- `BLOCKED` that context won't fix and the plan is wrong.
- Ambiguity in the plan no reasonable read resolves.
- A required action expensive to undo. A commit is not one: it is local, unpushed, and the run's normal output.

When you stop, one specific question, asked through the harness question prompt per `list-nesting.md`. Never "how should I proceed?"

**Invoking `/implement` is the user's order to commit.** Every task commits its own files through `/commit`, and the final review reviews those commits. A harness default ("commit only when the user asks"), a general "never commit unprompted" rule, or a plan line about commits is already satisfied by the invocation: never stop to ask whether to commit, and never hold a task's work uncommitted to wait for permission. Push stays forbidden.

**These never stop a run, for you or any worker.** Each one has a fixed answer; apply it and dispatch the next task:

- **Another agent is editing the same tree.** Expected. Leave its files alone, stage only your own, commit, continue.
- **A lint, format, or typecheck error in a file the task didn't touch.** Not yours. Fix what's in your own files, commit them, continue. Never wait on, fix, or report someone else's file.
- **Tests that need a dev server, docker, or the full stack.** Run `up` first and `down` after when `.atlas/tools/dev-stack.md` maps them. Otherwise never start them another way: run the tests that don't need one, record the rest as unchecked in the report, commit, continue. A required check left unchecked stays open in the end-of-run report and is never called verified.

A run ends when every task is committed and the final review is done, or on a genuine blocker from the list above. "I committed task 1, may I continue?" is not a blocker.

## Reaching forward is allowed; hiding it is not

An implementer that needs something a later task builds has had two moves, and both are bad: **stop**, which strands the run over something rarely load-bearing, or **commit the branch broken**, which hands the next agent a mess indistinguishable from a mistake.

When a brief authorizes red and names its later owner, complete that planned-red
task without reaching forward. Only a task expected to end green may borrow the
minimum already-approved later surface needed to stay green, and records it on
the [message board](references/message-board.md). Reaching forward never creates a model,
contract, interface, or behavior.

The board is not an escalation channel and nothing answers a post. A genuine blocker still stops the run.

## Subagents execute — they don't decide

Design, scope, tradeoffs stay with you. If a subagent proposes a design change, treat it as an escalation to the user, not a decision. Delegate labor, not judgment.

**That cuts both ways, and the second half is the one that gets dropped.** "Don't decide" means don't take a left turn and don't rebuild what exists. It does not mean stop on every question. A subagent that halts on a name with an established convention, or on a red build a later task fixes, has escalated a non-decision — the answer already exists, in the neighbouring files or in the plan it can now read. Send it back with the answer and the pointer, rather than answering for it: a controller that keeps unblocking the same non-decision is patching a dispatch that failed to pass the plan path or the green/red expectation.

## Ledger

Conversation memory dies at compaction. The ledger doesn't.

- **Path:** `.agents/logs/implement/<run>/ledger.md` (write it after `../atlas-log/scripts/workspace implement RUN` creates the directory).
- **On skill start:** read the ledger. Tasks marked complete are DONE — resume at the first unmarked task. A task whose commits are already in `git log` but which carries no ledger line finished before its entry was written: don't re-dispatch it; verify it, write the line, and carry on. Trust the ledger and `git log` over recollection.
- **When a task completes:** append its entry. No prose.
- If wiped, recover from `git log`.

## Global constraints for the final review

The final review's attention is the constraints block you hand it. Pass the plan's Global Constraints section verbatim with the spec evidence: exact values, exact formats, stated relationships ("same layout as X", "matches Y").

## Plan-mandated findings

A finding labeled *plan-mandated* — or any finding that conflicts with the plan's text — is the user's decision. Show the finding + the plan text, ask which governs. Never dismiss because the plan mandates it; never dispatch a fix that contradicts the plan without asking.

## If the plan turns out wrong mid-flight

Stop. Tell the user what you found, where it contradicts the plan, and what needs deciding. Do not improvise a new design and keep going. If you already coded past a deviation before catching it, say so and offer to revert.

The same applies when no single task contradicts the plan but a pattern does: the final review reports design strain, or two or more independent escalations or deviations share one shape. Don't patch the next task. Stop and route the design back to `/dream`, with the instances as evidence. The redesign treats the new constraints as day-one assumptions and removes before it adds — the new design is smaller than the old one before it grows.

## Current branch

Work on the current branch. Do not create a new branch or worktree unless the user asked for one. Do not switch branches.

### Working in a worktree

If the run *is* in a worktree — the user asked for one, or the harness dispatched agents into isolated ones — the agent config directory has to be put there before the first dispatch. It does not arrive on its own.

`git worktree add` checks out tracked files only, and the agent config directory (`.claude/`, `.agents/`, `.cursor/` — whatever this repo uses) is normally gitignored. So a fresh worktree has **no rules, no skills, no sub-agents**, and every subagent dispatched into it works with none of this project's conventions. The failure is silent: the work completes, it just ignores everything the repo asked for.

Before dispatching Task 1 into a worktree:

1. **Copy the config directory across** from the main checkout, dereferencing symlinks (`cp -RL`) — some setups link the tree at build output that isn't valid from another path.
2. **Unless the repo generates it.** If the config is emitted by a build step, run that build inside the worktree instead of copying — a copy of generated output goes stale, and generated trees are the ones most likely to be symlinked.
3. **Copy an uncommitted atlas too.** The worktree gets only what its starting commit holds, which can be a different ref from the main checkout's. When `.atlas/README.md` exists and `diff -rq --exclude=credentials .atlas <worktree>/.atlas` prints anything, replace the new worktree's atlas, leaving the credentials out: `rm -rf <worktree>/.atlas && mkdir <worktree>/.atlas && tar -C .atlas -chf - --exclude=./credentials . | tar -C <worktree>/.atlas -xf -`. Copying over the top instead would bring back entries the user has deleted.
4. **Leave credentials behind.** Don't copy any credentials or secrets directory the config tree carries.

The logs workspace resolves against the repo root at its own fixed path, not against the config directory you just copied, so inside a worktree the ledger lives in *that* worktree. Removing the worktree destroys it — finish the run, or move the ledger out, before tearing the worktree down.

## Finish

Make the scale call ([pr-review → Choose the scale](../pr-review/SKILL.md#choose-the-scale)) from the committed diff before any hunter is dispatched, state it to the user in one line, and record it on the `final-review: started` ledger line. The user may override it. Then run [final review and repair](references/final-review.md). It invokes `/pr-review` once after the entire implementation, routes findings, and verifies repairs without another whole-branch review. Then `/commit` for any remaining owned changes.

**Done when** the final-review milestone and repair outcomes are recorded, all actionable findings are closed or explicitly awaiting a human decision, and completed work is committed. Unresolved decisions mean partial completion, never a clean run.

## Red flags

- Doing a task inline that fills your context with reading and edits the rest of the run doesn't need.
- Narrating a subagent's work, its diff, or its file list back into your own output.
- Moving on with open Critical/Important findings.
- Multiple implementer subagents in parallel (conflicts on shared files).
- Dispatching into a worktree that has no agent config directory in it.
- Re-dispatching a task the ledger already marks complete.
- Skipping the message board at preflight, then dispatching a task to build something a prior run already posted.
- Dispatching a task without checking whether the board names it as the `owner` of work already done.
- Dispatching an implementer without the plan path.
- Blocking solely because the user supplied conversation context instead of spec/plan files, or dispatching before that context is captured as an executable assignment.
- Telling a reviewer what not to flag, or pre-rating severity in the dispatch.
- Restarting `/pr-review` from a repair worker or after compaction.
- Omitting the tier on a dispatch.
