---
name: dream
description: "[atlas] use when the user wants to design, plan, or think through a feature before building — produces an approved design"
---

# Dream

Turn a loose conversation into a sharpened, approved **design**. The conversation is the starting context — don't re-derive it from the repo.

<HARD-GATE>
Do NOT invoke any implementation skill, write any code, scaffold any project, or take any implementation action until you have presented a design and the user has approved it. This applies to EVERY project regardless of perceived simplicity.
</HARD-GATE>

Every project goes through this, including the ones that look too simple to need it — a todo list, a one-function utility, a config change. "Simple" is where unexamined assumptions cost the most. A design may be three sentences; it may not be skipped.

`dream` writes no file. The design lives in the conversation until the skill on the far side of the fork captures it.

Design judgments use `frontier` per the [dispatch policy](../investigate/references/model-tiers.md); bounded evidence gathering can use `fast`. The policy defines host limitations and escalation without moving the entire conversation into another agent.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

**One step per message.** Each step's output is its own message, within the budget in `writing.md`, and the message ends there. Never put two steps' output in the same message.

## 1. Seed from the conversation

Distil what has already been said into one or two sentences: the problem and the success signal. Don't list the user's asks back to them; they wrote them.

Scope is the user's. Design everything the seed describes as one unit; never propose splitting it or ask which piece goes first.

**Done when** the user has confirmed the seed.

## 2. Settle the model gate

Before approaches or dependent design, apply the router-resolved
`contract-first.md` rule. A new object, changed boundary, or unclear shape needs
an agreed model first. Read only the definitions and integrations needed to
resolve its types and compatibility with existing definitions, then preserve the
shape, compatibility evidence, and human approval in the design conversation for
the next artifact. Agreement does not permit creating files or code: existing
read-only checks may establish compatibility, while new contract checks wait for
whole-design approval and precede dependent behavior. Runtime behavior remains
separately unproven until it exists. If no model or boundary changes, state why
the gate is not applicable with the evidence that establishes it.

**Done when** applicable type and compatibility questions are resolved and the
human has explicitly agreed the model, or non-applicability is recorded with
evidence; dependent approaches have not started before this gate.

## 3. Clarify

This is where the real interview happens — but every question is pre-filtered before it reaches the user. Run the router in [`investigate`](../investigate/SKILL.md): **evidence** first — what the code, schema, tests, configuration, and history already say, cited — and **authority** only for what evidence cannot settle. A question the repo can already answer is legwork you owe, not a question the user owes you.

Read for evidence inline, against the specific question in hand. Don't open with a project survey; the chat is the context. Show the user only the evidence that changes a decision, one line each with its citation. Evidence that settles a question with no effect on what the user picks stays out of the message.

Ask each escalated question through the harness question prompt where there is one, per `list-nesting.md`.

**Done when** every open question has been routed, the ones evidence settled are answered, and the ones escalated to the user have been answered one at a time — purpose, constraints, and success criteria all covered.

## 4. Propose approaches

Two or three genuinely different approaches, with their trade-offs. Lead with your recommendation and why. Where the harness has a question prompt, the approaches are its options, per `list-nesting.md`.

**Where an approach rests on something nobody here has done before** — an unfamiliar API, a runtime whose behaviour is guessed at, a performance claim taken on faith — a throwaway spike settles it now, in minutes, instead of surfacing halfway through the build. Offer it only then, and only for the unknown itself: a script that answers the one question and gets deleted. Never a trial run of the real work, and never a default step — a design resting on nothing unknown does not get one.

**Done when** the user has picked an approach, or has redirected to one you didn't propose.

## 5. Present the design

In sections, each scaled to its complexity per `writing.md`, in a peer's voice — most get a few sentences; length follows how nuanced the section actually is, never a default. Ask after each whether it reads right, and go back when it doesn't. Cover architecture, components, data flow, error handling, testing. Where the design adds or changes an interface, present the caller's usage first — two or three realistic call sites — and derive the components and types from it.

Two things the sections must get right:

- **Isolation.** Break the system into units with one clear purpose each, talking through defined interfaces. For every unit: what it does, how it's used, what it depends on. If a consumer has to read a unit's internals to use it, or its internals can't change without breaking consumers, the boundary is wrong.
- **Existing code.** Where the design touches code that exists, read that area first and follow its patterns. Problems there that genuinely obstruct the work — a file grown too large, tangled responsibilities — belong in the design as targeted improvements. Unrelated refactoring does not.

Cut ruthlessly as you go: a feature nobody asked for is cheaper to leave out than to design.

**Done when** every section has been presented and approved, with no section still carrying an unresolved objection.

## 6. Fork

`dream` stops here — it runs no branch itself.

**First, check who called you.** If another skill invoked `dream` as one step of a longer flow — `relay` does — hand the approved design back to that skill and let it continue from its own next step. The fork below is not yours to resolve.

Otherwise the design forks two ways:

- **Build it** → `/spec`, which writes the design up as a spec document per [the artifact contract](../investigate/references/artifacts.md), self-reviews it, and gets it approved before `/blueprint` and `/implement`.
- **Not now** → `/ticket`, which captures it for later, elsewhere, or someone else.

Name the fork that applies — from context if it's already clear, otherwise by asking — and stop.

**Done when** control has returned to the calling skill, or the user knows which command comes next and nothing past the design has been started.

## Visual companion

Dream can show mockups, diagrams, and comparisons in a browser tab, through [canvas](../canvas/SKILL.md). **Offer it just-in-time, never upfront:** wait until a question would be clearer shown than told, then offer it as its own message:

> This next part is easier to show than tell. Want me to put mockups and diagrams in front of you as we go? If you're on a different machine, tell me and I'll make it reachable from there.

Only the offer, nothing alongside it. Then wait. On refusal, continue text-only and don't offer again unless the user raises it. If no visual question ever arises, never offer it.

On acceptance, follow `../canvas/SKILL.md` with `--skill dream` and a run name `<YYYY-MM-DD-slug>`. Per question, even after acceptance, apply canvas's show-or-tell test: a layout or diagram goes to the browser, a conceptual choice or tradeoff stays in the terminal.
