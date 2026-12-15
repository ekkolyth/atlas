---
name: review
description: "[atlas] use when a branch diff needs review against repo standards and its spec, or another skill needs a whole-branch review"
---

Two-axis review of the diff between `HEAD` and a fixed point the user supplies:

- **Standards** — does the code conform to this repo's documented coding standards?
- **Spec** — does the code faithfully implement the originating issue / PRD / spec?

Both axes run as **parallel sub-agents** so they don't pollute each other's context. Each reports its findings as [`investigate`](../investigate/SKILL.md) threads; this skill aggregates the two thread sets.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## Process

### 0. Consult atlas

Before spawning the parallel review sub-agents, invoke `/atlas-recall` with a one-line query — from the branch name + PR title (or the first commit's subject if no PR/branch signal) — and `--files` set to the diff (`git diff --name-only <fixed-point>...HEAD`).

Attach the returned digest to BOTH the Standards and Spec sub-agent prompts — same block, both sides — so each reviewer sees the tools, decisions, pitfalls, and vocabulary the branch was supposed to respect. The Standards reviewer weighs atlas `decision` entries alongside the repo's documented rules; the Spec reviewer treats `constraint` entries as spec addenda.

Skip silently if the repo has no atlas.

**Done when** the digest has been attached to both prompts, or its absence has been confirmed.

### 1. Pin the fixed point

Whatever the user said is the fixed point — a commit SHA, branch name, tag, `main`, `HEAD~5`, etc. If they didn't specify one, ask for it.

Capture the diff command once: `git diff <fixed-point>...HEAD` (three-dot, so the comparison is against the merge-base). Also note the list of commits via `git log <fixed-point>..HEAD --oneline`.

Confirm the fixed point resolves (`git rev-parse <fixed-point>`) and the diff is non-empty.

**Done when** the fixed point resolves, the diff command has been run once and is non-empty, and the commit list is captured — or the bad ref / empty diff has been reported and the run stopped, rather than carried into two parallel sub-agents.

### 2. Identify the spec source

Look for the originating spec, in this order:

1. Issue references in the commit messages (`#123`, `Closes #45`, GitLab `!67`, etc.). Detect the host from `git remote -v` and fetch:
   - GitHub → `gh issue view <n>`
   - GitLab → `glab issue view <n>`
2. A path the user passed as an argument.
3. A PRD/spec file under the atlas's `docs/specs/` or the repo's spec-tracking directory (`docs/`, `specs/`, or equivalent) matching the branch name or feature.
4. Re-check the atlas digest from step 0 for any `context` entry whose body mentions the branch's domain — project facts that surface relevant pointers.
5. If nothing is found, ask the user where the spec is. If they say there isn't one, the **Spec** sub-agent will skip and report "no spec available".

**Done when** a spec source is in hand, or its absence has been confirmed with the user.

### 3. Identify the standards sources

Anything in the repo that documents how code should be written, such as `CODING_STANDARDS.md` or `CONTRIBUTING.md`.

**Standards versus smells.** A documented-rule breach or evidenced inconsistency is distinct from a possible code smell. Label smells as judgement calls and cite the concrete maintenance consequence, not just a pattern name. Documented repo conventions override generic heuristics. Duplication alone does not authorize extraction, and a subjective naming preference is not a consistency violation. Return unresolved design choices to the orchestrator; only evidence-settled or explicitly approved changes become repair tasks. Apply this distinction to existing review criteria, not a new smell checklist.

The router-resolved `contract-first.md` and `verification.md` rules are standards
sources when the diff adds or changes a model, boundary, or verification. Check
for a preserved approved model agreement where applicable, and for evidence that
reaches the claimed behavior; do not duplicate those rules in the review brief.

**Done when** every standards-source file in the repo has been located, or their absence confirmed.

### 4. Size the tier and spawn both sub-agents in parallel

Use compatible review roles at `frontier` per the [dispatch policy](../investigate/references/model-tiers.md). Assign report paths in the run folder the [logs layout](../atlas-log/references/logs.md) defines, whose path `../atlas-log/scripts/workspace review <run>` prints, and use compact returns. `/implement` uses its group reviewer during work and `/pr-review` once at the end; this standalone skill is not an additional automatic finishing pass.

Send a single message with two `Agent` tool calls, one per axis, each at the chosen tier.

**Standards sub-agent prompt** — include:

- The full diff command and commit list.
- The list of standards-source files and the Standards versus smells paragraph from step 3.
- The "Red flags for agent contributors" section of the installed `codebase-design` skill. A red flag the diff introduces is a judgement call, reported with its concrete maintenance consequence.
- The brief: "Report every place the diff violates a documented standard as an `investigate` thread — one thread per violation, Status/Evidence/Resolution per that format, each Evidence claim cited `path/to/file:42`. Cite the standard (file + rule) in the Resolution. Distinguish hard violations from judgement calls. Skip anything tooling enforces. Under 400 words."

**Spec sub-agent prompt** — include:

- The diff command and commit list.
- The path or fetched contents of the spec.
- The brief: "Report as `investigate` threads — one per finding, Status/Evidence/Resolution, each Evidence claim cited `path/to/file:42`, each Resolution quoting the spec line: (a) requirements the spec asked for that are missing or partial; (b) behaviour in the diff that wasn't asked for (scope creep); (c) requirements that look implemented but where the implementation looks wrong. Under 400 words."

If the spec is missing, skip the Spec sub-agent and note this in the final report.

**Done when** both sub-agents (or the one available axis) have returned their thread sets, each thread carrying Status, cited Evidence, and a Resolution.

### 5. Aggregate

Present the two thread sets under `## Standards` and `## Spec` headings, verbatim or lightly cleaned — still one thread per finding, in the Status/Evidence/Resolution shape. Do **not** merge or rerank threads across axes — the two axes are deliberately separate (see _Why two axes_).

End with a one-line summary: total threads per axis, and the worst issue _within each axis_ (if any). Don't pick a single winner across axes — that's the reranking the separation exists to prevent.

**Done when** both thread sets are presented under their own heading and the per-axis summary line is written, with no thread merged or reranked across axes.

## Why two axes

A change can pass one axis and fail the other:

- Code that follows every standard but implements the wrong thing → **Standards pass, Spec fail.**
- Code that does exactly what the issue asked but breaks the project's conventions → **Spec pass, Standards fail.**

Reporting them separately stops one axis from masking the other.
