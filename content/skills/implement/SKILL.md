---
name: implement
description: "[atlas] use when building agreed work from artifacts or conversation — one subagent per task, review-gated"
disable-model-invocation: true
---

Build agreed work from written artifacts or settled conversation context. Delegate every task to a fresh subagent. You orchestrate; you do not write code inline.

This is the feature lane. A **fix-shaped plan** — one derived from a root cause rather than from a spec — belongs to `/repair`.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## Entry — resolve the execution source

Two entry paths feed the same workflow:

- **Artifacts supplied:** read the feature plan and its spec when available, per [the artifact contract](../investigate/references/artifacts.md). Reuse them; do not rewrite sufficient artifacts. Missing requirements may be supplied by settled conversation context, not guessed.
- **Conversation supplied:** recover the agreed outcome, exclusions, and constraints; inspect the affected code and applicable patterns. The orchestrator prepares a compact execution brief at `<workspace>/execution.md` using the logs isolation rules below. No prerequisite `/spec` or `/blueprint` invocation, separate spec, transcript dump, or reapproval of settled decisions.

The compact brief contains the agreed requirements and their source (existing artifact references or a concise record of the user's decisions), a `## Global Constraints` section, and ordered `## Task N: <name>` sections. Each task names its owned files, dependencies and interfaces, acceptance/verification criteria, applicable inspected patterns, and whether it ends green; if not, name the later task supplying the missing piece. Behavioral changes use test-first steps; convention/content-only work names appropriate checks instead of a manufactured failing test. After whole-design approval, record observed passing authoritative model/type checks, and the IDL or sample/schema check for a wire boundary, before dependent behavior; unresolved or failed evidence blocks dispatch of that behavior. One task is enough for bounded work. Follow the shared dispatch policy's evidence requirements; concise does not mean leaving workers to design the change.

The readiness gate is **settled requirements, an executable assignment, and any
model agreement required by the router-resolved `contract-first.md` rule**, not
pre-existing files. Preserve that agreement and its evidence in the source;
reuse it without replaying approval. Resolve implementation facts from inspected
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

Attach the returned digest to every downstream subagent dispatch as part of the Global Constraints block passed to `implementer.md` and `reviewer.md`. The digest names the tools, decisions, pitfalls, constraints, and vocabulary the work must respect.

If no atlas exists, skip Preflight silently and continue — atlas is optional.

Then read the [message board](references/message-board.md) — `scripts/message-board` prints its directory. Earlier runs leave notices there about what they built, needed, changed, or tripped over. Fold anything touching this plan's files into the same constraints block; a `built` post naming a helper Task 4 was about to write is worth more than anything else you will read this run, and worth nothing if it never reaches Task 4.

**Done when** the digest and the board's relevant posts are in hand and attached to the constraints block, or the absence of an atlas has been established.

## Working from a ticket

Where the plan or the user names a ticket, `issue-tracker.md` applies for the whole run: move it to a `started` status before Task 1, link the PR to it if one is opened, and never mark it complete. Resolve statuses by kind, not by name.

No ticket in play → nothing to do here.

## Logs isolation

The workspace is a run folder in the [logs layout](../atlas-log/references/logs.md): `.agents/logs/implement/<run>/`, where `<run>` is `YYYY-MM-DD-<slug>`, or `YYYY-MM-DD-<TICKET>-<slug>` when the plan or the user names a ticket. The date is the day the run starts. An artifact-backed run takes its slug from the plan filename with any leading date and the `.md` stripped: a plan at `…/2026-07-09-foo-plan.md` → `foo-plan`. A conversation-backed run uses the agreed work's short name, not `execution`. Before creating either workspace, look for an existing `implement/*-<slug>/` run under any date and check whether its saved source and ledger belong to this work: resume that run, keeping its original date, if so; otherwise choose an unused slug suffix without overwriting it. Compute `<run>` once and pass it as `RUN` to every sub-script; `../atlas-log/scripts/workspace implement RUN` creates the directory and prints its path.

All logs artifacts (execution brief when needed, task briefs, reports, review packages, ledger) live in that run folder, anchored to the current git root by the scripts. Skills this run calls, such as `/pr-review` and `/repair`, write into the same folder. This path is independent of the repo's config directory; standalone specs/plans retain their artifact-contract locations. Record the selected execution-source path in the ledger once. Resume via that path and ledger, not a fresh summary or a newly dated workspace.

Every logs-writing script takes `RUN` and fails hard when it is missing or off the layout. `review-package` takes `SKILL` before it.

## Shape

Read the shared [dispatch policy](../investigate/references/model-tiers.md): explicit compatible role and concrete model on every dispatch, `mid` implementation, `frontier` group review and final review. Use its brief, return, escalation, and sparse codebase-decision contracts.

Reviews batch at dependency boundaries; implementer dispatch does not. Derive **review groups** from the dependencies the plan already records per task — no new plan syntax. A group is a run of tasks, in plan order, none of which depends on another task in the same group. The first task that depends on one already in the group closes it and opens the next. A group of one reviews one task.

For a new or unfamiliar pattern reused by later tasks, close the group after its first representative implementation. Validate the pattern before repeating it; this is an earlier group boundary, not another review layer. Existing familiar patterns need no pilot.

**One group, no group review.** A group review is a barrier for later groups. When the plan forms a single group, skip steps 4–6: final review is the run's only review. Still run step 7, marking ledger lines `final review only` in place of `review clean`. State the grouping to the user in one line before Task 1 — `groups: 1 → no group review, final review only` — and record it in the ledger.

Per task, in plan order within the group:

1. **Brief** — `scripts/task-brief RUN PLAN_FILE N`. Prints the brief file path.
2. **Check the board for this task, then dispatch implementer** ([implementer.md](implementer.md)) with the task brief path, **the execution-source path as `PLAN_FILE`**, the report path (`<workspace>/task-N-report.md`), and any interface facts prior tasks established. The shared source lets a worker distinguish a dependency a later task supplies from an actual contradiction. Conversation-backed work uses the same dispatch, never inherited chat as a substitute.
3. **Handle status.** `DONE` → next task. `DONE_WITH_CONCERNS` → resolve correctness concerns. `NEEDS_CONTEXT` → provide evidence and resume the same worker when supported. `BLOCKED` → use the shared escalation contract; no speculative retries. Preserve minor/nit findings in the group report for the final repair queues.

   A `built` post naming this task as its `owner` means part of it is already in the tree. Put that in the dispatch — what was taken, how far it got, where it is — or the subagent rebuilds work that exists and the group review inherits two implementations to reconcile.

   **No reply:** inspect report progress and host status before deciding the dispatch failed. Do not duplicate a running worker or treat a partial report as completion. Use the shared dispatch policy's fallback.

Then once, for the group as a whole:

4. **Package** — `scripts/review-package implement RUN BASE HEAD`. `BASE` = SHA recorded before the group's *first* implementer dispatch; `HEAD` = the commit its last task left. One package spanning the whole group. Never `HEAD~1`.
5. **Dispatch group reviewer** ([reviewer.md](reviewer.md)) with every brief and report in the group, one package, and an assigned review report path. Review this group and its interfaces; reserve the full branch for the final review.
6. **Fix loop.** Critical/Important findings → orchestrator resolves the cause and any contract question → one delegated `/repair` worker for the bounded fixes → focused group re-review. Repeated misunderstanding returns to the orchestrator to correct the brief; do not loop guesses. A clean review closes immediately. Delegated repair never launches reviewers or the final review itself.
7. **Verify integration and mark ledger.** Run the affected group's required integration checks once, including broader tests when its interfaces warrant them. A required check that needs a dev server, docker, or the full stack follows [Continuous](#continuous). Reuse unchanged evidence; do not repeat a suite for each worker. Append one line per task: `Task N: complete (group <base7>..<head7>, review clean)`.

**A group is a barrier.** No task of the next group is dispatched until the current group's review has closed with no open Critical or Important finding. That is what stops a defect propagating into work built on top of it.

**Done when** every task in the plan carries a ledger line and no group review holds an open Critical or Important finding.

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
- A per-task summary, a per-group summary, or a running tally. The ledger is the
  record — that's what it's for.

At the end of the run: what shipped, what's open, where the ledger is. Not a
tour of the tasks.

A controller that produces more text than its subagents has inverted the skill.
The whole point of farming out is that the work — and its narration — happens
somewhere other than this context window.

## A wide break is a work queue

Follow the shared [wide-break work queue](references/wide-break-work-queue.md).

## A fresh subagent per task

Each task gets its own subagent, carrying that task, the interfaces it touches, and the global constraints. Nothing else — no accumulated summary of what earlier tasks did, no running narrative of the session. Prior work reaches a later task as an interface fact or not at all.

## Continuous

Do not check in between tasks. "Should I continue?" wastes the user's time. Only stop for:

- `BLOCKED` that context won't fix and the plan is wrong.
- Ambiguity in the plan no reasonable read resolves.
- A required action expensive to undo. A commit is not one: it is local, unpushed, and the run's normal output.

When you stop, one specific question, asked through the harness question prompt per `list-nesting.md`. Never "how should I proceed?"

**Invoking `/implement` is the user's order to commit.** Every task commits its own files through `/commit`, and the group gates review those commits. A harness default ("commit only when the user asks"), a general "never commit unprompted" rule, or a plan line about commits is already satisfied by the invocation: never stop to ask whether to commit, and never hold a task's work uncommitted to wait for permission. Push stays forbidden.

**These never stop a run, for you or any worker.** Each one has a fixed answer; apply it and dispatch the next task:

- **Another agent is editing the same tree.** Expected. Leave its files alone, stage only your own, commit, continue.
- **A lint, format, or typecheck error in a file the task didn't touch.** Not yours. Fix what's in your own files, commit them, continue. Never wait on, fix, or report someone else's file.
- **Tests that need a dev server, docker, or the full stack.** Never start them and never ask to. Run the tests that don't need one, record the rest as unchecked in the report, commit, continue. A required check left unchecked stays open in the end-of-run report and is never called verified.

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
- **On skill start:** read the ledger. Tasks marked complete are DONE — resume at the first unmarked task. A task whose commits are already in `git log` but which carries no ledger line was implemented before its group's review ran: don't re-dispatch it, fold it into the group and carry on. Trust the ledger and `git log` over recollection.
- **On a clean group review:** append the entries, one per task in the group. No prose.
- If wiped, recover from `git log`.

## Global constraints for reviewers

The reviewer's attention is the constraints block you hand it. Copy verbatim from the plan's Global Constraints section: exact values, exact formats, stated relationships ("same layout as X", "matches Y"). Process rules (YAGNI, test hygiene) live in the reviewer template — don't restate them.

## Reviewer ⚠️ items

Group reviewers may report ⚠️ items — requirements they can't verify from the diff (live in unchanged code, span groups). Resolve each one yourself before the group's ledger lines go in. Real gap → send back to the implementer of the task it belongs to, re-review the group.

## Plan-mandated findings

A finding labeled *plan-mandated* — or any finding that conflicts with the plan's text — is the user's decision. Show the finding + the plan text, ask which governs. Never dismiss because the plan mandates it; never dispatch a fix that contradicts the plan without asking.

## If the plan turns out wrong mid-flight

Stop. Tell the user what you found, where it contradicts the plan, and what needs deciding. Do not improvise a new design and keep going. If you already coded past a deviation before catching it, say so and offer to revert.

The same applies when no single task contradicts the plan but a pattern does: a group reviewer reports design strain, or two or more independent escalations or deviations share one shape. Don't patch the next task. Stop and route the design back to `/dream`, with the instances as evidence. The redesign treats the new constraints as day-one assumptions and removes before it adds — the new design is smaller than the old one before it grows.

## Current branch

Work on the current branch. Do not create a new branch or worktree unless the user asked for one. Do not switch branches.

### Working in a worktree

If the run *is* in a worktree — the user asked for one, or the harness dispatched agents into isolated ones — the agent config directory has to be put there before the first dispatch. It does not arrive on its own.

`git worktree add` checks out tracked files only, and the agent config directory (`.claude/`, `.agents/`, `.cursor/` — whatever this repo uses) is normally gitignored. So a fresh worktree has **no rules, no skills, no sub-agents**, and every subagent dispatched into it works with none of this project's conventions. The failure is silent: the work completes, it just ignores everything the repo asked for.

Before dispatching Task 1 into a worktree:

1. **Copy the config directory across** from the main checkout, dereferencing symlinks (`cp -RL`) — some setups link the tree at build output that isn't valid from another path.
2. **Unless the repo generates it.** If the config is emitted by a build step, run that build inside the worktree instead of copying — a copy of generated output goes stale, and generated trees are the ones most likely to be symlinked.
3. **Leave credentials behind.** Don't copy any credentials or secrets directory the config tree carries.

The logs workspace resolves against the repo root at its own fixed path, not against the config directory you just copied, so inside a worktree the ledger lives in *that* worktree. Removing the worktree destroys it — finish the run, or move the ledger out, before tearing the worktree down.

## Finish

Make the scale call ([pr-review → Choose the scale](../pr-review/SKILL.md#choose-the-scale)) from the committed diff before any hunter is dispatched, state it to the user in one line, and record it on the `final-review: started` ledger line. The user may override it. Then run [final review and repair](references/final-review.md). It invokes `/pr-review` once after the entire implementation, routes findings, and verifies repairs without another whole-branch review. Then `/commit` for any remaining owned changes.

**Done when** the final-review milestone and repair outcomes are recorded, all actionable findings are closed or explicitly awaiting a human decision, and completed work is committed. Unresolved decisions mean partial completion, never a clean run.

## Red flags

- Writing code yourself instead of dispatching.
- Narrating a subagent's work, its diff, or its file list back into your own output.
- Skipping a group's review in a multi-group run.
- Reviewing without a package file, or with one that doesn't span the whole group.
- Dispatching a task from the next group while the current group's review is open.
- Moving on with open Critical/Important findings.
- Multiple implementer subagents in parallel (conflicts on shared files).
- Dispatching into a worktree that has no agent config directory in it.
- Re-dispatching a task the ledger already marks complete.
- Waiting on a silent dispatch instead of checking the report path and `git log`.
- Skipping the message board at preflight, then dispatching a task to build something a prior run already posted.
- Dispatching a task without checking whether the board names it as the `owner` of work already done.
- Dispatching an implementer without the plan path.
- Blocking solely because the user supplied conversation context instead of spec/plan files, or dispatching before that context is captured as an executable assignment.
- Telling a reviewer what not to flag, or pre-rating severity in the dispatch.
- Restarting `/pr-review` from a repair worker or after compaction.
- Omitting the tier on a dispatch.
