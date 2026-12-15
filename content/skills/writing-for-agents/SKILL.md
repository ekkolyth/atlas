---
name: writing-for-agents
description: "[atlas] use when writing or editing anything an agent reads — a skill, a rule, AGENTS.md or CLAUDE.md, a doc behind a pointer"
web: true
---

Reference for writing any document an agent consumes: a skill, a rule, an `AGENTS.md` / `CLAUDE.md`, a doc reached by a pointer. The packaging differs; the writing does not. A document exists to wrangle determinism out of a stochastic system. **Predictability** — the agent taking the same _process_ every run, not producing the same output — is the root virtue; every lever below serves it.

When the document is a skill, the skill mechanics linked at the end cover invocation, the description, router skills, and shipping. When it is a rule, the `authoring-rules` skill decides where it belongs. **Bold terms** are defined in the glossary, also linked at the end.

## Context pointers

A **context pointer** is a reference held in the agent's context that names out-of-context material and encodes the condition for reaching it. A skill's description is one; a line in `AGENTS.md` naming a doc is the same object. The pointer's _wording_, not its target, decides when the agent reaches the material, and how reliably. A must-have target behind a weakly worded pointer is a variance bug: sharpen the wording first, and inline the material only if sharpening fails.

A pointer states what the material is and lists the **branches** that should trigger reaching it. An always-loaded pointer costs on every turn, so it earns harder pruning than the body:

- **Front-load the leading word** — the pointer is where it does its triggering work.
- **One trigger per branch.** Synonyms that rename one branch are **duplication**; keep only genuinely distinct branches.
- **Cut identity the body already carries.**

## The two loads

Every document and pointer spends one of two budgets:

- **Context load** — always-loaded material on the agent's window: an always-on rule, an `AGENTS.md` line, a skill description. It spends tokens and attention whether or not it fires.
- **Cognitive load** — the human as index: which documents exist and when to reach for each. It is the price of human agency, not a cost to minimise; spend it where human judgement matters.

Material reached through a pointer escapes context load at the price of the pointer's line; material with no pointer at all rides entirely on cognitive load.

## Information hierarchy

A document is built from **steps** and **reference**, mixed freely. Rank each piece by how immediately the agent needs it:

1. **In-file step** — what the agent does, in order. The primary tier.
2. **In-file reference** — consulted on demand. Often a legitimately flat peer-set.
3. **Disclosed reference** — pushed into a separate file behind a context pointer, from a sibling file through **external reference** any document can point at.

Push too little down and the top bloats; push too much and you hide what the agent needs. **Progressive disclosure** moves material down the ladder so the top stays legible. Branching is the cleanest test: inline what every branch needs, disclose what only some reach. In-file reference that should be disclosed buries the steps and makes attending to them a coin-flip.

**Co-location** decides what sits beside a piece once placed: a concept's definition, rules, and caveats under one heading, so reading one part brings its neighbours. The document should read like documentation written for the agent.

## Steps and completion criteria

Every step ends on a **completion criterion**. Two properties make it a lever:

- **Clarity** — can the agent tell done from not-done? A vague bound invites **premature completion**, pulled by the visible **post-completion steps**. Sharpen the bound first. Only if it is irreducibly fuzzy _and_ you observe the rush, hide the later steps by splitting — and hiding works only across a real context boundary: a hand-off or a subagent dispatch.
- **Demand** — "every modified model accounted for" forces thorough **legwork** where "produce a change list" does not. Demand binds flat reference too: "every rule applied".

The strongest criteria are checkable and exhaustive.

## When to split

- **By sequence** — split a run of steps where post-completion steps tempt the agent to rush the one in front of it. Merging sequences does the reverse.
- **By invocation** — skills only; see the skill mechanics.

## Leading words

A **leading word** is one plain, explicit term for one concept, reused every time that concept appears (_lesson_, _contract_, _completion criterion_). Repeated as a token, never as a sentence, it accumulates a distributed definition and anchors behaviour in the fewest tokens. It anchors execution in the body and invocation in a pointer, most reliably when the same word lives in your prompts, docs, and code. Pick the word a developer would say out loud; no metaphors and no coined words — `writing.md` holds the language standard.

Hunt for passages that collapse into one: "the files you created or modified this session" → _your files_.

Steer toward the **positive**. A prohibition drags the forbidden behaviour into context and makes it more available — that is **negation**. State the target ("write one-line comments") so the banned behaviour is never spoken. A prohibition earns its place only as a hard guardrail with no positive phrasing, and even then pairs with the positive target.

## Pruning

- Each meaning has a **single source of truth**.
- The **environment** is a source of truth too: scripts, config, directory layout, `--help` output. A document restating it is a **cache**, worth its load only when the lookup is expensive. Cache what looking cannot find — the unwritten convention, the reason behind a choice, the gotcha no config confesses.
- Check every line for **relevance**; without a pruning discipline the default fate is **sediment**.
- Hunt **no-ops** sentence by sentence and delete the whole failing sentence. The test is model-relative: settle a disagreement by running the document, not by debate.

## Failure modes

Diagnose a misbehaving document with these: **premature completion**, **duplication**, **sediment**, **sprawl**, **no-op**, **negation**, and the **home-repo leak** below. Each is defined in the glossary.

## Repo-agnostic by default

Shipped skills and rules reach every repo that installs them. A **home-repo leak** hardcodes what only the authoring repo has — service names, hosts, `@org/*` packages, internal helpers, secret names — or writes a generic procedure entirely in the home repo's vocabulary, so it reads correctly and cannot be translated.

- Name a dependency only when it is a cross-project standard the reader plausibly has — `zod`, `vitest`, `gh`, `docker`.
- Read project facts from a repo-local file (the atlas, `rules/local/`, a skill's own repo-local config) rather than embedding them. Say where to look and what shape to expect; if it is missing, derive it and offer to write it.
- Use placeholders over real values: `<user>@<host>`, `<compose-path>`.
- A personal-infrastructure skill whose whole job is one service names that service.

Before shipping, grep your org and product names against the document; every hit needs a reason.

Skill mechanics — invocation, the description, router skills, surface fences, shipping:

[`SKILL-MECHANICS.md`](SKILL-MECHANICS.md)

Full definitions of every **bold term**:

[`GLOSSARY.md`](GLOSSARY.md)
