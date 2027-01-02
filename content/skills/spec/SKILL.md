---
name: spec
description: "[atlas] use when an approved design needs writing down as a spec before /blueprint or /ticket"
---

# Spec

Specification judgments use `frontier` per the [dispatch policy](../research/references/model-tiers.md); use its host-resolution rules rather than assuming the parent can switch models.

Turn an approved design into a spec precise enough for `/blueprint` to plan against, or for `/ticket` to capture unbuilt. `spec` is the second link in **design → spec → plan → implement**: it takes a design — the one just approved in a `/dream` session earlier in this conversation, or one the user describes from scratch — writes it down, checks it, gets it approved, then ends at a fork.

Before writing dependent work, apply the router-resolved `contract-first.md`
rule: this spec is where Part 1 step 4 records the agreed shape, or the
no-change evidence, from the design.

Name the framework the project is built on, if it has one, and apply the
framework rung of `reuse-before-building.md`. The spec records each approval
that rule requires; ask for one the user has not given before writing that
part. For a new project built on a framework, the spec records running the
framework's official initializer, or the replacement the user approved for it,
as a requirement.

## When there's no /dream session

Ask the user to describe the design before writing anything: the problem, the approach, the architecture, error handling, testing. Don't invent details they haven't given — ask one question at a time through the harness question prompt where there is one (`list-nesting.md`), the way `/dream` does, until the design is clear enough to write down.

**Done when** the design covers problem, approach, architecture, error handling, and testing, whether carried over from `/dream` or gathered here.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

## 1. Write the spec

Follow the **Spec** contract in [the artifact contract](../research/references/artifacts.md), including its location ladder for where the document lands. Write it per `writing.md`, in a peer's voice — an agent reads this cold, so keep every contract item, cut the padding around them.

**Done when** the spec exists at the location the ladder resolved to, every
contract item is filled, and the applicable model agreement or evidence-backed
non-applicability is preserved — nothing left as a placeholder.

## 2. Self-review

Reread the draft with fresh eyes:

1. **Placeholder scan** — any "TBD", "TODO", incomplete section, vague requirement? Fix it.
2. **Internal consistency** — do any sections contradict each other, or does the architecture not match the feature descriptions?
3. **Scope check** — anything beyond what the design approved? Cut it.
4. **Ambiguity check** — could any requirement read two ways? Pick one and make it explicit.

Fix inline as issues surface; no separate re-review pass.

**Done when** all four checks pass against the current draft with nothing left unfixed.

## 3. User review gate

Ask the user to review the written spec before proceeding:

> "Spec written to `<path>`. Please review it and let me know if you want changes before we move on."

Wait for the response. Changes requested → make them, re-run the self-review, ask again.

**Done when** the user has approved the spec as written, with no outstanding change request.

## 4. Fork

This is where `spec` stops — it writes no code and runs no branch itself.

**First, check who called you.** If another skill invoked `spec` as one step of a longer flow — `relay` does — then the fork below is not yours to resolve. Hand the approved spec back to that skill and let it continue from its own next step. It has work to do that you cannot see, and taking its fork skips it.

Otherwise the spec forks two ways:

- **Build it now** → `/blueprint`, the next link in **design → spec → plan → implement**, turning the spec into bite-sized, test-first tasks.
- **Not now** → `/ticket`, which files the spec as tickets in the project's tracker instead.

Name the fork that applies — from context if it's already clear, otherwise by asking — and stop.

**Done when** control has returned to the calling skill, or the user knows which command comes next and nothing past the spec has been started.
