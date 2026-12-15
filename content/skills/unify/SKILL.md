---
name: unify
description: "[atlas] use when overlapping planning docs need reconciling so parallel agents don't collide"
disable-model-invocation: true
---

# Unify

Two or more planning docs describe overlapping work. Left alone, parallel agents build against each doc independently and land conflicting systems in the same shared domain — duplicate helpers, contradictory schemas, colliding files. `unify`'s job is to prevent that: make the docs agree — grounded in the code, gated by the user, left **parallel-safe**: buildable at the same time without colliding.

**The run model.** Every plan's agent starts at the same moment from the same base commit, each in its own git worktree, with no way to reach the others, and runs its plan to the end in one pass. Nothing a sibling plan writes ever appears in another plan's worktree. Plans never carry a run order, a wait on another plan, an assertion that stops an agent, a handoff, or a follow-up. The only point where plans meet is the merge after every agent has finished.

The docs are *claims*, not truth. The repo is **ground truth**. A doc that says a module exists, a field is named X, or a system works a certain way is asserting — verify before you believe. Reconcile on top of an unchecked claim and the error propagates into every downstream decision.

Work the steps in order.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Read both in full

Read every doc end to end, not excerpts. You cannot spot a contradiction you have only one side of.

**Done when** each doc has been read whole.

## 2. Check every claim against ground truth

For each thing a doc asserts about the code — a file, a module, a symbol, a data shape, a taxonomy — `grep` and read the real thing. Log where the doc and the repo disagree; those are contradictions too, often the sharpest.

Do not skip this because the docs "look consistent with each other." Two docs can agree with each other and both be wrong about the code — the repo settles it.

**Done when** every load-bearing claim in either doc is confirmed against the repo, or logged as a conflict.

## 3. Name each contradiction as a thread

One contradiction per thread, named and presented in `investigate`'s format (see the `investigate` skill), with the Evidence pulled from step 2 rather than restated. Rank the set most-severe-first: which thread, once resolved, collapses the others. That **load-bearing** thread heads the list.

Watch the framing error: contradictions that look like "two different designs" are often one system whose layers you misread. State your read, hold it loosely — step 4 corrects it.

**Done when** every conflict from step 2 is exactly one thread, ranked load-bearing first.

## 4. Route each thread

These are design decisions — not yours to make. Drive every thread through `investigate`'s routing step, taking the load-bearing thread first since its answer often collapses the others.

Record each decision as it lands. When an answer contradicts a doc, that doc gets edited in step 6 — not silently dropped.

**Done when** every thread is resolved on a citation or a recorded user decision, or left open with the single outstanding question named.

## 5. Trace blast radius before any code change

When a decision implies touching live code — a rename, a field swap, a moved boundary — do not recommend it blind. `grep` the symbol, read *every* callsite, and surface the **blast radius**: what breaks, the snag the trace reveals (a missing asset, a constraint the code already enforces), and 2–3 concrete options with a recommendation. The user picks. Never unilaterally pick the destructive option.

**Done when** for each implied code change, every reader of the touched symbol has been read, and the snag + options put to the user.

## 6. Unify into parallel-safe plans

Edit the docs to the decisions. Any doc that is a spec, not yet a task-by-task plan, route through `/blueprint` (see the `blueprint` skill) so it becomes executable — carrying the seams below into the plan.

Then make the set **parallel-safe** — three guarantees, written into every plan so parallel tracks don't collide:

- **Disjoint file ownership.** No file is written by two plans, so the branches merge without conflicts. State which plan owns which paths. If both must touch one file (a shared roster, a shared constants), assign it to one owner; the other leaves it alone.
- **Disjoint test homes.** Each plan's tests live where the others' don't (e.g. `tests/battle/*` standalone vs `love . test` selftest appends), so the suites never collide.
- **Explicit contract seams.** Every shape two plans share is written into both plans and flagged "change in lockstep." Sort each seam by whether both sides compile against it:
  - **Compiled against** — a type, an interface, a function signature, a module one plan implements and another imports. The consumer's worktree needs it to exist, and an agent writing its own copy produces two versions that conflict at merge. These go on the **shared base** in step 7, once. The owning plan fills in the implementation; consumers only import.
  - **Read or written in each side's own code** — a JSON payload, a queue message, a file format, where each side parses or produces it with code it owns. Both plans carry the shape; nothing goes on the base.

No plan may depend on code a sibling plan writes. If it does, the shared piece moves to the base or into the consuming plan — never into a wait.

Add a shared-seams section to each plan stating all three guarantees, listing what the shared base provides, and cross-referencing sibling plans by path.

**Done when** every plan is edited to the decisions, no file is written by two plans, test homes are disjoint, every seam is documented on both sides and sorted into base or plan-only, and no plan contains a run order, a cross-plan wait, a stopping assertion, a handoff, or a follow-up.

## 7. Commit the shared base

Write every compiled-against seam from step 6 as code — types, interfaces, signatures, and stubs that compile and fail loudly if called before the owner fills them in — and commit it to the branch the worktrees will be cut from. Each plan's first task assumes that commit is present; none re-creates it. A consumer plan's tests reach a stubbed seam through a fake that implements the base interface, so they pass before the owner's implementation exists.

Then check each plan against the base alone: everything its tasks import exists either on the base or in files that plan creates.

**Done when** the shared base is committed, and every plan can build and pass its own tests in a worktree holding only the base and that plan's own work.
