---
name: blueprint
description: "[atlas] use when an approved spec needs a bite-sized test-first build plan — after /spec, before /implement"
---

# Blueprint

Turn an approved spec into a plan an engineer executes without re-deriving contracts. Give exact files, behavior, interfaces, inspected patterns, and verification commands. Examples prevent invented patterns; they are not a demand for line-for-line copying. Use `frontier` planning and plan review per the [dispatch policy](../research/references/model-tiers.md).

Read the approved spec, and save the plan, wherever [the artifact contract](../research/references/artifacts.md) resolves the location — don't hardcode a path.

Apply the router-resolved `contract-first.md` rule before planning dependent
work. Reuse the spec’s agreed shape or no-change evidence; a missing agreement
blocks the plan. Schedule the Part 1 step 5 checks ahead of the tasks that
depend on them.

The plan below is **feature-shaped**: every task derives from the spec's requirements. `diagnose` produces the other shape, **fix-shaped**, deriving from a root cause instead — same Plan schema either way, per the artifact contract.

`blueprint` is the middle of the chain: `/dream` produces the design, `/spec` writes it up as a spec, `blueprint` turns it into tasks, `/implement` executes them. It writes the plan and stops — it does not invoke `/implement`.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

## Framework first

Name the framework the project is built on, or the one the spec names for a new project, per `reuse-before-building.md`. Read its documentation for each thing the plan touches, and any instructions or skills the framework installs in the project.

- In a new project built on a framework, Task 1 runs the framework's official initializer, or the replacement the user approved for it, and checks the result. A second framework gets its own initializer task next. No feature task comes before them.
- Every task follows the framework rung of `reuse-before-building.md`.
- The approval that rule requires is recorded in the atlas or the spec, or in the plan when the user gives it during `blueprint`. With no approval, stop and ask before planning the task.

**Done when** the plan header names the framework, and every task that touches something the framework provides cites the documentation it follows or the user's approval to do otherwise.

## File structure first

Before tasks, map the files: what gets created or modified, and the one responsibility each holds. This locks the decomposition.

- Clear boundaries, well-defined interfaces, one responsibility per file.
- Files that change together live together — split by responsibility, not by layer.
- Follow the codebase's existing patterns. Don't unilaterally restructure; a split is fair only when a file you're already touching has grown unwieldy.

**Done when** every file the spec implies is mapped to a create/modify entry and a single responsibility.

## Task right-sizing

A task is the smallest unit that carries its own test cycle and is worth a fresh reviewer's gate. Fold setup, config, scaffolding, and docs into the task whose deliverable needs them. Split only where a reviewer could reject one task while approving its neighbour. Every task ends on an independently testable deliverable. Each initializer task from Framework first stands alone; its deliverable is the initialized project passing the framework's own checks.

**Done when** no task can be split further without one half depending on the other, and no two tasks share one testable deliverable.

## Bite-sized steps

Each behavioral step is one action (2–5 min): write the failing acceptance or
regression test → run it, watch it go red → minimal code to pass → run it,
watch it go green → commit. For mechanical or content-only work, name the
appropriate existing checks from the router-resolved `verification.md` rule;
do not invent a failing behavioral test. Existing agreed behavioral verification
still applies and cannot be dropped by relabeling the edit.

**Done when** every task decomposes into steps this small with verification that
matches its behavioral or mechanical nature — a step that isn't is folded into
finer ones.

## Plan header

Every plan starts with the fields the artifact contract's Plan entry requires — the named spec it derives from, up front:

```markdown
# [Feature] Implementation Plan

> **Executing this:** run it task-by-task with `/implement`. Steps use `- [ ]` checkboxes for tracking.

**Spec:** [path or name of the approved spec this plan derives from]
**Goal:** [one sentence]
**Architecture:** [2–3 sentences]
**Framework:** [the framework the project is built on and its version, or "none"]
**Tech stack:** [key libraries]

## Global constraints

[The spec's project-wide rules — version floors, dependency limits, naming/copy
rules, platform requirements — one line each, exact values copied verbatim. Every
task implicitly inherits this section. Never add a line restricting commits: each
task commits through `/commit`, and `/implement`'s review gates depend on it.]

---
```

## Task structure

````markdown
### Task N: [Behavioral component]

**Files:**
- Create: `exact/path/to/file.ts`
- Modify: `exact/path/to/existing.ts:123-145`
- Test: `exact/path/to/file.test.ts`

**Interfaces:**
- Consumes: [exact signatures this task uses from earlier tasks]
- Produces: [exact names + types later tasks rely on — the implementer sees only
  their own task, so this block is how they learn neighbouring names and types]

**Framework:** [the framework documentation this task follows, or the approval to
do otherwise and where it is recorded; omit when the task touches nothing the
framework provides]

**Green at end of task:** yes | no — [if no: what is still broken, and the task
number that supplies it; a named later owner may provide planned red work]

- [ ] **Step 1: Write the failing test**

```ts
test('specific behaviour', () => {
    expect(fn(input)).toBe(expected)
})
```

- [ ] **Step 2: Run it, watch it go red**

Run: `<exact test command>` — expect FAIL ("fn is not defined")

- [ ] **Step 3: Minimal implementation**

```ts
export const fn = (input: Input): Output => expected
```

- [ ] **Step 4: Run it, watch it pass**

Run: `<exact test command>` — expect PASS

- [ ] **Step 5: Commit** — via `/commit` (handles the project commit style, secrets filter, no `Co-Authored-By`)
````

For a mechanical or content-only task, replace the failing-test/red/green steps
with the exact existing checks required by `verification.md`; retain every
already-agreed behavioral check.

The template illustrates structure only: never copy its dummy `fn`, inputs, or constant return into a real plan. Replace them with inspected pattern references and concrete behavioral cases or explicitly labeled proposed new code. For each reference state its invariant and assumptions. When a new pattern will repeat across tasks, identify its first representative implementation so `/implement` can review it before reuse.

**Green at end of task** is the field that stops implementers panicking. A plan
built in steps has broken intermediate states by design, but the implementer sees
one task and reads a red build as the plan being wrong. Answer it in the plan and
the question never gets asked: `no — imports `renderRow` from Task 4` tells the
implementer that red is the expected outcome and names where the fix lives.

Answer it for every task, `yes` included. An omitted field reads as an oversight,
and the implementer escalates on the first failing build anyway.

**Done when** every task states its files, its consumed and produced interfaces, its green-or-red end state, and steps concrete enough that the implementer never re-derives a name or a decision the spec already settled.

## No placeholders

Every step holds the actual content the engineer needs. These are plan failures — never write them:

- "TBD", "TODO", "implement later", "fill in details"
- "add appropriate error handling" / "add validation" / "handle edge cases" — name the case the design requires, or leave the line out
- "write tests for the above" with no concrete cases, expected results, or inspected test pattern
- "similar to Task N" without an exact reference and applicable contract
- a step that says what to do but supplies neither a grounded implementation pattern nor enough explicit behavior and interfaces to implement it
- invented code — a plausible abstract illustration written to satisfy the line above
- references to types, functions, or methods defined in no task

**Provenance.** Open every cited file and confirm the pattern. Existing examples are real inspected code, preferably referenced rather than pasted. New code is labeled proposed implementation of the stated contract; never invent illustrative examples just to fill a code block. Explain the invariant and applicability of each pattern. Workers may adapt mechanics inside the approved contract, but must escalate a mismatch, new interface, or behavior change instead of improvising. A reference does not substitute for concrete error cases and expected results where the design names them.

**Done when** none of the above appear anywhere in the plan, and every code block is either code the task creates or a citation whose file and line range you opened and confirmed.

## Adversarial review

Every task inherits this plan. A wrong step is copied into the work forty times before anyone notices, and the implementer that finds it can only escalate — so the plan is the cheapest artifact in the chain to check and the most expensive to get wrong.

**Dispatch one compatible reviewer at `frontier`** using the shared policy, with an assigned report path in the run folder the [logs layout](../atlas-log/references/logs.md) defines, whose path `../atlas-log/scripts/workspace blueprint <run>` prints. Give it the spec, the plan, and this framing:

> Assume this plan is wrong. Find where. You are not judging whether it is good — you are locating the step that will break when someone executes it literally, having read nothing else.
>
> - A code block citing a file that doesn't hold the pattern claimed. **Open every cited file and check the line range.**
> - A name, type, or signature used in one task and defined in none.
> - A step that says what to do but not how, or that assumes context only the plan's author has.
> - A spec requirement no task covers, and any task covering something the spec never asked for.
> - A task that cannot end where it claims — its test cannot pass with only the code in it, or it is marked green while depending on a later task.
> - A task that hand-builds something the project's framework provides — routing, persistence, migrations, sessions, validation, a wire format — without the approval `reuse-before-building.md` requires, recorded in the spec, the plan, or the atlas. **Open the framework's documentation and check.** In a new project built on a framework, a Task 1 that is neither the framework's official initializer nor a replacement with that approval.
> - A task whose design hits a red flag in `codebase-design`'s "Red flags for agent contributors": split ownership, two ways to do one task, importable internals, or a hand-synced list.
>
> Report findings only, each naming the task number and what breaks. No praise, no summary. If the plan is sound, say so in one line.

Fix what it finds. A finding that contradicts the spec is the user's call, not yours — surface both and ask.

**Done when** the reviewer has run and every finding is either fixed or escalated to the user.

## Self-review

Then read the spec with fresh eyes and check the plan against it yourself. You run this — no subagent:

1. **Spec coverage** — every spec requirement maps to a task. List gaps, add tasks.
2. **Placeholder scan** — hunt the red flags above. Fix inline.
3. **Type consistency** — names, signatures, and types used in later tasks match what earlier tasks defined. `clearLayers()` in Task 3 but `clearFullLayers()` in Task 7 is a bug — no task may refer to a name no task defines.
4. **Green/red honesty** — every task carries the field, and every `no` names a real later task that supplies the missing piece. A `no` pointing at nothing is a plan that never goes green.

Fix inline; no re-review.

**Done when** all four checks pass without a fix pending.

## Handoff

Save the plan at the location the artifact contract resolved, then tell the user where it landed and that it's ready for `/implement`. Stop there — `blueprint` does not run `/implement` or write any code itself.

**Done when** the plan file exists at that location, the user has been told its path, and no code has been written.
