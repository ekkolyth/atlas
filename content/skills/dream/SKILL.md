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

Design judgments use `frontier` per the [dispatch policy](../research/references/model-tiers.md); bounded evidence gathering can use `fast`. The policy defines host limitations and escalation without moving the entire conversation into another agent.

**Seed the checklist with this skill's steps before step 1**, per `general-behavior.md` → Show the checklist.

**One step per message.** Each step's output is its own message, within the budget in `writing.md`, and the message ends there. Never put two steps' output in the same message.

## 1. Seed from the conversation

Distil what has already been said into one or two sentences: the problem and the success signal. Don't list the user's asks back to them; they wrote them.

Scope is the user's. Design everything the seed describes as one unit; never propose splitting it or ask which piece goes first.

**Done when** the user has confirmed the seed.

## 2. Settle the model gate

When the project is built on a framework, or the user names one for a new project, its documentation is evidence. Read how the framework does each thing the design needs before proposing a model, asking a question, or proposing an approach, per `reuse-before-building.md`.

Before approaches or dependent design, run Part 1 steps 1–3 of the
router-resolved `contract-first.md` rule, and keep the result in the design
conversation for the next artifact.

**Done when** applicable type and compatibility questions are resolved and the
human has explicitly agreed the model, or non-applicability is recorded with
evidence; where the project has a framework, its documentation for each thing
the design needs has been read and cited; dependent approaches have not started
before this gate.

## 3. Clarify

This is where the real interview happens — but every question is pre-filtered before it reaches the user. Run the router in [`research`](../research/SKILL.md): **evidence** first — what the code, schema, tests, configuration, and history already say, cited — and **authority** only for what evidence cannot settle. A question the repo can already answer is legwork you owe, not a question the user owes you.

Read for evidence inline, against the specific question in hand. Don't open with a project survey; the chat is the context. Show the user only the evidence that changes a decision, one line each with its citation. Evidence that settles a question with no effect on what the user picks stays out of the message.

Ask each escalated question through the harness question prompt where there is one, per `list-nesting.md`.

**Done when** every open question has been routed, the ones evidence settled are answered, and the ones escalated to the user have been answered one at a time — purpose, constraints, and success criteria all covered.

## 4. Propose approaches

Two or three genuinely different approaches, with their trade-offs. Lead with your recommendation and why. Where the harness has a question prompt, the approaches are its options, per `list-nesting.md`.

**Where an approach rests on something nobody here has done before** — an unfamiliar API, a runtime whose behaviour is guessed at, a performance claim taken on faith — a throwaway spike settles it now, in minutes, instead of surfacing halfway through the build. Offer it only then, and only for the unknown itself: a script that answers the one question and gets deleted. Never a trial run of the real work, and never a default step — a design resting on nothing unknown does not get one.

**Done when** the user has picked an approach, or has redirected to one you didn't propose.

## 5. Present the design

Work the design out in full before presenting any of it: architecture, components, data flow, testing, and error handling for failures the feature can actually hit in the way it's used. Where the design adds or changes an interface, start from the caller's usage — two or three realistic call sites — and derive the components and types from it.

Three things the design must get right:

- **Framework.** Apply the framework rung of `reuse-before-building.md`. A part of the design that needs the approval that rule requires is a decision: ask it.
- **Isolation.** Break the system into units with one clear purpose each, talking through defined interfaces. For every unit: what it does, how it's used, what it depends on. If a consumer has to read a unit's internals to use it, or its internals can't change without breaking consumers, the boundary is wrong.
- **Existing code.** Where the design touches code that exists, read that area first and follow its patterns. Problems there that genuinely obstruct the work — a file grown too large, tangled responsibilities — belong in the design as targeted improvements. Unrelated refactoring does not.

Present the design to the user as **behaviors**, one per message. A behavior is one thing the system does once this is built, said in one or two sentences, in the words the user has used in this conversation.

Each behavior you ask about carries one **decision**: a choice that changes what the system does or what it costs, and that evidence could not settle. Put the decision in the question. Describe each option by what happens, with a concrete example, and lead with your recommendation.

A behavior with no decision is stated, not asked. Collect those and list them, one line each, in the last message, then ask for approval of the design as a whole.

Name a file, function, field, or pattern when the user used that name first, when the name is the decision, or when the user asks for the detail. Everything else you worked out goes into `/spec`, where the user reviews it in writing.

Before sending, check the message: the user can answer it from the message alone, without opening the repo.

Cut ruthlessly as you go: a feature nobody asked for is cheaper to leave out than to design.

**Done when** every decision has been answered, the behaviors with no decision have been listed, and the user has approved the design as a whole.

## 6. Fork

`dream` stops here — it runs no branch itself.

**First, check who called you.** If another skill invoked `dream` as one step of a longer flow — `relay` does — hand the approved design back to that skill and let it continue from its own next step. The fork below is not yours to resolve.

Otherwise the design forks two ways:

- **Build it** → `/spec`, which writes the design up as a spec document per [the artifact contract](../research/references/artifacts.md), self-reviews it, and gets it approved before `/blueprint` and `/implement`.
- **Not now** → `/ticket`, which captures it for later, elsewhere, or someone else.

Name the fork that applies — from context if it's already clear, otherwise by asking — and stop.

**Done when** control has returned to the calling skill, or the user knows which command comes next and nothing past the design has been started.

## Visual companion

Dream can show mockups, diagrams, and comparisons in a browser tab, through [canvas](../canvas/SKILL.md). **Offer it just-in-time, never upfront:** wait until a question would be clearer shown than told, then offer it as its own message:

> This next part is easier to show than tell. Want me to put mockups and diagrams in front of you as we go? If you're on a different machine, tell me and I'll make it reachable from there.

Only the offer, nothing alongside it. Then wait. On refusal, continue text-only and don't offer again unless the user raises it. If no visual question ever arises, never offer it.

On acceptance, follow `../canvas/SKILL.md` with `--skill dream` and a run name `<YYYY-MM-DD-slug>`. Per question, even after acceptance, apply canvas's show-or-tell test: a layout or diagram goes to the browser, a conceptual choice or tradeoff stays in the terminal.
