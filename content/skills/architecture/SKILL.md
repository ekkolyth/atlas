---
name: architecture
description: "[atlas] use when scanning the codebase for module-deepening opportunities and picking one from an HTML report"
disable-model-invocation: true
---

# Architecture Review

Surface architectural friction and propose **deepening opportunities** — refactors that turn shallow modules into deep ones. The aim is testability and AI-navigability.

This command is _informed_ by the project's domain model and built on a shared design vocabulary:

- Run the `/codebase-design` skill for the architecture vocabulary (**module**, **interface**, **depth**, **seam**, **adapter**, **leverage**, **locality**) and its principles (the deletion test, "the interface is the test surface", "one adapter = hypothetical seam, two = real"). Use these terms exactly in every suggestion — don't drift into "component," "service," "API," or "boundary."
- The project's vocabulary in `.atlas/vocabulary/` gives names to good seams; decisions recorded under those terms record choices this command should not re-litigate.

## Process

### 1. Explore

Read the project's vocabulary (`.atlas/vocabulary/`) and any decisions recorded under terms in the area you're touching first.

Then use the Agent tool with `subagent_type=Explore` to walk the codebase. Don't follow rigid heuristics — explore organically and note where you experience friction:

- Where does understanding one concept require bouncing between many small modules?
- Where are modules **shallow** — interface nearly as complex as the implementation?
- Where have pure functions been extracted just for testability, but the real bugs hide in how they're called (no **locality**)?
- Where do tightly-coupled modules leak across their seams?
- Which parts of the codebase are untested, or hard to test through their current interface?

Apply the **deletion test** to anything you suspect is shallow: would deleting it concentrate complexity, or just move it? A "yes, concentrates" is the signal you want.

**Done when** every candidate friction point has been checked against the deletion test, and the survivors are named module-by-module, ready to render.

### 2. Present candidates as an HTML report

Write the report as a full-document HTML file into the canvas `screen_dir`, so nothing lands in the repo's tracked files. Follow `../canvas/SKILL.md`, starting the server with `../canvas/scripts/start-server.sh --project-dir <git root> --skill architecture --run <YYYY-MM-DD-slug> --open`, and give the user the full URL. Use a fresh filename for each run. The server injects `../canvas/scripts/browser-theme.css` into the report, so don't inline it: the report uses its Satoshi and Atkinson Hyperlegible Mono font roles, palette, radii, focus treatment, and compass/wordmark treatment instead of inventing a report-local theme. Tailwind and Mermaid stay as CDN resources.

For each candidate, render a card with files, problem, solution, wins (in locality/leverage terms), a before/after diagram, and a recommendation-strength badge, closing with a top-recommendation section. The full scaffold, diagram patterns, and styling rules are in [HTML-REPORT.md](HTML-REPORT.md) — follow it rather than improvising a layout.

**Use `.atlas/vocabulary/` for domain vocabulary, and the `/codebase-design` vocabulary for the architecture.** If the vocabulary defines "Order," talk about "the Order intake module" — not "the FooBarHandler," and not "the Order service."

**Decision conflicts**: if a candidate contradicts a decision recorded under a term, only surface it when the friction is real enough to warrant revisiting that decision. Mark it clearly in the card (e.g. a warning callout: _"contradicts decision on [[Order]] from 2026-04-12 — but worth reopening because…"_). Don't list every theoretical refactor a decision forbids.

Do NOT propose interfaces yet. After the file is written, ask the user: "Which of these would you like to explore?"

**If the user asks to ticket candidates**, run the `/ticket` skill for them, whether or not they also pick one to explore. The architecture vocabulary stays in the report: a ticket says what the friction causes, in plain words. The candidate's proposed solution hasn't been investigated yet, so the ticket marks it undecided.

**Done when** the report is written, the user has the full canvas URL, and they have picked one candidate or had their chosen candidates filed. Continue to step 3 only for a picked candidate.

### 3. Drive the picked opportunity through investigate

The picked candidate's problem, solution, and wins are not yet decisions — they're open questions about constraints, dependencies, the shape of the deepened module, what sits behind the seam, and which tests survive. Turn each into a **thread** and run the `/investigate` skill's router over the set. See `investigate/SKILL.md` for the thread format and the router; this step restates neither.

Side effects happen inline as threads resolve — run `/atlas-init vocabulary` to keep the vocabulary current as you go:

- **Naming a deepened module after a concept not in `.atlas/vocabulary/`?** Add the term via `/atlas-init vocabulary`.
- **Sharpening a fuzzy term while resolving a thread?** Update the term via `/atlas-init vocabulary` right there.
- **User rejects the candidate with a load-bearing reason?** Offer to record a decision under the relevant term, framed as: _"Want me to record this as a decision under [[Term]] so future architecture reviews don't re-suggest it?"_ Only offer when the reason would actually be needed by a future explorer to avoid re-suggesting the same thing — skip ephemeral reasons ("not worth it right now") and self-evident ones.
- **The candidate already has a ticket from step 2?** Record what was settled as a comment on that ticket, since its text still says the solution is undecided.
- **Want to explore alternative interfaces for the deepened module?** Run the `/codebase-design` skill and use its design-it-twice parallel sub-agent pattern.

**Done when** every thread on the picked candidate is `resolved` or `open` with its outstanding question named, per the router's completion criterion, and a candidate filed in step 2 has a comment on its ticket saying what was settled.

### 4. Hand off

This skill stops at a resolved (or explicitly open) thread set — it does not write code. Once the picked opportunity's threads are driven, the deepening becomes a feature: hand it to `/dream` to shape into a design.

**Done when** the user has been pointed at `/dream` with the resolved thread set as its starting material.
