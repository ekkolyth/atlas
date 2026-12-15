---
name: authoring-rules
description: "[atlas] use when recording a convention or decision — rule vs atlas vs docs, which rule layer, and where the repo keeps its rules"
---

# Authoring rules

Everything about rules: the two layers, which one a convention belongs in, and
when the thing in your hands isn't a rule at all.

## The two layers

| Layer | Location | Owner |
|---|---|---|
| Shipped (cross-project) | harness-native rules dir, such as `.claude/rules/**` or `.codex/rules/**`, excluding `local/` | `atlas sync` — overwritten whenever sync installs (a new release, or harness flags), which records its release in the committed `.atlas.config.json` at the repo root |
| Local (repo-specific) | `.agents/rules/local/**` | the repo — `atlas sync` preserves it |

Claude, Cursor, and Copilot receive native `rules/local/` mirrors. Edit the shared source, not a mirror.

**Always read the local layer.** Not optional context. Read it before starting
work in an unfamiliar repo, and whenever the task touches a domain a local rule
names. It carries what the shipped rules deliberately leave open: actual import
paths, the approved package per domain, schema layout, deployment shape, service
boundaries.

Where a local rule and a shipped rule disagree, **the local rule wins** — it was
written with knowledge of this codebase.

## Router — where does this belong?

You've learned something and want it recorded. Route on what kind of thing it
is, not on how important it feels.

| It is | Goes to | The test |
|---|---|---|
| A convention — how to do something here, applying again and again | a **rule** | Would someone doing this task need to *follow* it? |
| A decision, incident, constraint, canonical term, or tool pick | the **atlas** | Is it a *reason*, not an instruction? |
| Evergreen prose explaining how the system works | **project docs** | Does someone need to *understand* it rather than obey it? |
| Plainly visible from the code, or already in git history | **nowhere** | Would a five-minute skim surface it? |
| True only for this conversation | **nowhere** | Will it still be true next month? |

The rule/atlas boundary is the one people get wrong. *"Validate on blur,
revalidate on change"* is a rule — it instructs. *"We picked TanStack Form over
RHF because of the field-array ergonomics"* is an atlas `tools/` entry — it
explains. *"Convex swallows module-load throws in http.ts"* is an atlas `pitfall`,
while *"never call expensive constructors at Convex module top"* is the rule that
falls out of it. Both can be worth writing; they don't go in the same place.

See `consult-atlas-first` for the atlas surfaces and their kinds.

### If it's a rule — which layer?

One question: *would this be true in a repo that shares none of this code?*

- **Yes → shipped.** Cross-project. Putting it in `rules/local/` means every
  other repo re-learns it the hard way.
- **No → `rules/local/`.** Repo-specific. Putting it in a shipped rule
  propagates it to every unrelated repo that runs `atlas sync`.

## Locating the home in an unfamiliar repo

In rough order of authority:

- `.claude/rules/**` or `.agents/rules/**` — the two layers above.
- A build step that generates rules. Emitted files are not the source; find the
  source and edit that.
- `.cursor/rules/**`, `.github/instructions/**`.
- An `AGENTS.md` or `CLAUDE.md` already at the root — add a section, not a
  sibling.
- `CONTRIBUTING.md` or a `docs/` tree carrying conventions in prose.

Check every one before concluding a repo has none.

## Never invent a home

- **Never create `CLAUDE.md`** because you need somewhere to put a convention.
  It shadows whatever the repo actually uses. Same for `AGENTS.md`,
  `.cursorrules`, `.windsurfrules`, and every other agent dotfile.
- **Never write the user's global config** (`~/.claude/CLAUDE.md`,
  `~/.config/**`) — it loads in every project they open, and it is theirs.
- **Found nothing?** Say so and ask. A repo with no rules directory made that
  choice; creating one is not a side effect of recording a preference.

Proceed on your own only where the convention is **provable** — cite it from
files you read this turn; don't infer it. Appending to a file that already
exists proves itself. A new file's name or location does not: show the pattern
(`research-before-proposing.md` sets the bar at three real occurrences), or
name what you'd create and ask.

A rule filed in the wrong place is worse than no rule: it applies invisibly,
survives cleanup, and resurfaces months later as a surprise.

## A shipped rule names behavior, not your API

Passing the layer test isn't enough. A rule can be genuinely cross-project and
still be unusable elsewhere because it's *written* in one project's vocabulary.
Two ways that happens:

- **A bare project identifier.** "All caught errors must go through
  `surfaceError` from `@/lib/error`." No other repo has that function or that
  path. The reader can't comply; they can only guess at the intent.
- **A generic principle expressed as a private API.** The behavior is right for
  everyone, but it's specified as method names, option fields, and env vars from
  one internal package — `.every(window)`, `SlowThreshold`, `LOG_JSON`. This one
  is sneaky: it *passes* the layer test, because the underlying convention really
  would hold anywhere. It just arrives as a spec for a library the reader doesn't
  have.

**The test:** could someone in an unrelated repo follow this without renaming
anything? If they'd have to mentally translate your factory, your helper, or your
option struct into their own, the rule is under-generalized.

State the contract; let the local layer name the implementation:

> **Shipped:** the shared logger should expose a way to rate-limit repeating
> lines, keyed on the message, so cron and healthcheck loops don't flood.
> **Local:** that's `.every('10m')` from the project's logging package.

Naming a real dependency is fine when the dependency is itself a cross-project
standard — `zod`, `vitest`, `chi`, `biome`. The line is whether a reader could
plausibly already have it. Nobody else has your `@org/*` packages.

When an example needs a name that doesn't generalize, use a placeholder — `<the
project's error reporter>` rather than `surfaceError`. A placeholder that reads
awkwardly is a signal the rule is describing your implementation instead of the
behavior.

Same discipline applies to skills, which ship the same way — see
`writing-for-agents`.

## Capture it when you learn it, not later

When a repo-specific convention surfaces mid-task — an import path that isn't
obvious, the approved package for a domain, a service boundary, a footgun that's
true here and nowhere else — offer to write it down before moving on. One
question:

> That looks repo-specific. Write it to `rules/local/` so it survives?

On yes, write it and carry on. If `rules/local/` doesn't exist yet, create it —
it's a `mkdir`, not an installation errand. `atlas sync` creates the
directory when it is absent and preserves it when it already exists, so a fresh
repo has a local layer even before someone writes the first rule.

On no, drop it, finish the task, and don't ask again this session.

Don't defer this to the end of a task. The convention is clearest at the moment
it surfaces, and a rule nobody wrote is indistinguishable from one nobody knew.

## Never edit a shipped rule in place

An edit to `.claude/rules/<anything>.md` outside `local/` does not survive. Two
different failure modes depending on where you are:

- **In a consuming repo** — `atlas sync` extracts over the shipped tree on
  the next install and the edit is gone.
- **In the repo that authors the rules** — `.claude/rules/*` are copies of build
  output, refreshed by the build. The next build overwrites the edit, which is
  faster and more confusing than waiting for a release installation.

Write to the upstream source instead. In the authoring repo that's the rule
package's `content/rules/` directory, followed by a rebuild. From any other
repo you can't reach it — write the convention to `rules/local/` so the work
isn't lost, and propose it upstream separately. A shipped-rule change reaches
other repos only after a `v<version>` GitHub release is published and each repo
runs `atlas sync`; a green local build does not mean anyone else can see it yet.

## Local rules are untracked by default

`.agents/` is gitignored (see `output-discipline`), so `rules/local/**` normally lives
on one machine only — it doesn't travel to a fresh clone, and each git worktree
starts without it. That's the intent: this layer is local preference, which is
also why `atlas sync` will not touch it.

A repo can opt into tracking it with a `.gitignore` carve-out, which must be
**stepwise** — re-include each directory level, then its contents. The obvious
`!.agents/rules/local/**` form silently does nothing, because git never descends
into an ignored directory to reach a negation beneath it.

Don't assume a local rule you wrote is visible to anyone else. Check rather than
guess: `git check-ignore -v` against a real **file** path under `rules/local/`.
A directory path reports only the matched parent and reads as a false negative.

## Naming

One file per topic, kebab-case, named for the domain it governs
(`bun-workspace.md`, `env-generation.md`, `mobile-distribution.md`). A local rule
that extends a shipped rule says so in its opening line and names the shipped
rule it builds on, rather than restating it.
