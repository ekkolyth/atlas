---
name: ui-audit
description: "[atlas] use when auditing consumer code against UI library primitives — shadowed elements, token overrides, off-scale styles"
---

# ui-audit

Audit a consumer codebase against its UI library. The library is the source of truth: primitives own visuals; callsites use primitives; callsites do not reimplement, override, or shadow them.

## Companion rule

Detection obeys `research-before-proposing` — read primitive source before flagging any consumer. No blind grep, no shape inferred from a filename, no assumed API.

## Portability

- No hardcoded paths, workspace names, or package manager names in this skill.
- Illustrative code uses placeholders (`<Button>`, `apps/x/foo.tsx`) — never a real product identifier.
- The UI library is discovered per repo: workspace packages whose `name` matches `*/ui` or `@*/ui`. If more than one matches, ask. If none match, exit cleanly ("no UI library found — nothing to audit").
- Verify commands are read from the workspace's `package.json` scripts (`lint`, `typecheck`, or equivalents). Fallbacks: `biome check --write <files>`, `tsc --noEmit`.

## Flow

### Phase 0 — Mode selection

Present:

```
A. Full sweep         — every consumer file in the workspace.
B. Since <ref>        — files changed since main / HEAD~N / branch / tag (defaults to main).
C. Subtree <path>     — files under the given path only.
D. Primitive hygiene  — audit inside the UI library itself.
```

Resolve to a scoped file list. Mode-specific scope:

- **A/B/C (consumer audit):** exclude the UI library's own primitives directory (walk the library's public entry point / index re-exports to find the primitive source files).
- **D (primitive hygiene):** target = the primitives directory ONLY. Skip R1 + R2 (a primitive cannot shadow or reimplement itself). Run R3, R5, R6, R7 against the primitive files with heightened confidence — a violation inside the library affects every consumer.

Universal exclusions:

- `*.test.*`, `*.stories.*`, `*.spec.*`.
- `_generated`, `generated`, `.next`, `dist`, `build`, `node_modules`.

### Phase 1 — Load primitive registry

Read every primitive file discovered in Phase 0. For each, extract:

- Export name (e.g. `Button`, `Input`, `Card`, `Dialog`).
- Semantic element rendered (`button`, `input`, `textarea`, `select`, `a`, `div`, …).
- Fingerprint tokens from `className`: the set of visual utilities it owns (`bg-*`, `border*`, `rounded-*`, `shadow-*`, `text-<size>`, `focus-visible:*`, `aria-invalid:*`, hover/active states, sizing).

Registry shape: `{ exportName, semanticElement, fingerprint, filePath }[]`.

### Phase 2 — Scan consumers

Iterate the scoped file list. Walk JSX elements. Apply the ruleset (below) against the registry. Confirm any suspicious hit by reading the file. **No blind grep.** Every thread must:

1. Cite the primitive it compares against and the exact tokens that triggered it.
2. Cite a **working reference** — an existing correct usage of the same primitive elsewhere in the codebase — or explicitly state `no working reference — new pattern`. A fix without a working reference is a design proposal and must be flagged as such.
3. For standardize-X style audits, enumerate every instance of the target pattern before proposing fixes. Never stop at first-touched.

### Phase 3 — Report

Chat-only markdown. Totals line, then one table per rule group. Example shape (placeholder file path):

```
R1: 3 · R2: 4 · R3: 2 · R4: 12 · R5: 1 · R6: 5 · R7: 6

## R2 — Reimplementation (4 threads)

| # | File:Line | Offender | Proposed fix | Confidence |
|---|-----------|----------|--------------|------------|
| 1 | apps/x/foo.tsx:42 | `<div className='border border-input bg-transparent shadow-xs …'>` | `<InputSurface>` (MISSING PRIMITIVE — queued) | high |
```

### Phase 4 — Walk rule groups

Per group, ask:

```
R2 — Reimplementation (4 threads). Choose:
A. Apply all      — execute the proposed fix on every offender in the group.
B. Review + edit  — walk each offender; approve/tweak/skip individually.
C. Skip group     — leave all R2 threads alone this pass.
```

- `A` → apply, print `✓ R2 · 4/4 applied`.
- `B` → per-offender inline prompt. Forced to B by default for `TOKEN_MISSING`, `INTENTIONAL_OVERRIDE`, and low-confidence threads.
- `C` → skip.

### Phase 5 — Missing-primitive queue

R2 offenders without a covering primitive land in a tail section:

```
## Missing primitives (2)

| Suggested name | Shape hint | First seen |
|----------------|-----------|-----------|
| InputSurface   | Input-shaped wrapper around arbitrary child | apps/x/foo.tsx:42 |
| MutedTile      | bg-muted rounded-md p-3 | apps/x/bar.tsx:14 |
```

Do NOT invent primitives. Present:

```
A. Leave queued           — print list, exit. You handle primitive additions separately.
B. Open follow-up spec    — write <atlas>/docs/specs/YYYY-MM-DD-ui-primitives-followup.md (atlas resolved per the artifact contract) with the queue as the seed.
C. Discuss inline         — expand each entry with the offender snippet + shape rationale; no writes.
```

R2 threads tied to a queued primitive are recorded as skipped for this pass.

### Phase 6 — Summary

Print:

```
Applied: R1 3/3, R2 3/4 (1 skipped), R3 2/2, R4 12/12, R5 0/1 (needs token), R6 5/5
Queued primitives: 1 — InputSurface
```

### Phase 7 — Verify + commit handoff

1. Collect the set of files modified this pass.
2. Lint: run the repo's lint script scoped to touched files. Discover the script from `package.json`. Fallback: `biome check --write <files>` if biome is present.
3. Typecheck: run the repo's typecheck script. Fallback: `tsc --noEmit`.
4. Gate:
   - Both pass → proceed to step 5.
   - Either fails → **stop.** Print the failing output, list the touched files, exit. Do not commit.
5. Invoke the sibling `/commit` skill. It stages, formats, and commits per the project's commit style. `ui-audit` never runs `git add` or `git commit` directly.

## Ruleset

The R1–R7 definitions — detection, fix pattern, and confidence — live in [`../design/references/ui-checks.md`](../design/references/ui-checks.md). Apply them as written there.

## Interaction style

Every user decision point uses A/B/C options with a one-line description per option. Never a bare "what next?" or an open-ended prompt.

The user answers with a single letter. Acknowledge the choice in one line before executing (e.g. `R2 → B (walk each).`). Then act.

## Out of scope

- Inventing new primitives. R2 offenders without a covering primitive are queued (Phase 5) — a human decides whether to add the primitive.
- Auto-inserting imports in target files. Rely on the file's existing imports; only add an import when the target primitive is already imported elsewhere in the same file.
- Non-JSX consumers (Vue, Svelte, Angular).
- Non-Tailwind styling systems.
- Native-mobile primitive libraries (NativeWind and similar). A separate registry with different tokens would be needed; deferred.

## Next step

`ui-audit` ends on a `/commit` handoff (or on a verify failure). To make the audit part of ongoing hygiene, re-run it before each PR: `/ui-audit` → `B. Since main`.
