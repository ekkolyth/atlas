---
name: atlas-recall
description: "[atlas] use when searching the atlas before a non-trivial change, or as the preflight step other skills run before dispatch"
argument-hint: "<query> — free text, or --files <glob> (at least one required; both together narrow to their union)"
---

Reads across `context/`, `vocabulary/`, and `tools/` and hands back the entries a task actually needs — ranked, with a path and a one-line excerpt per match, never the full body and never a merged document. Every digest leads with a compressed summary of `$ATLAS/vision.md` — the anchor the entries serve — so every caller, human or skill, starts from the same understanding of what the project is for. There's no separate lookup mechanism to size-check or branch on: every atlas file is small and already sharded by concern, so a direct pass over the frontmatter is cheap no matter how many entries exist. Two independent inputs, usable alone or together: free-text `<query>` against the fields each surface actually carries, and `--files <glob>` against every `appliesTo` glob in scope. This is the one skill every other atlas skill and every working skill (`/implement`, `/diagnose`, `/review`, `/triage`) reaches for first — reading is the cheap, constant habit; `/atlas-update`, `/atlas-modeling`, and `/atlas-tools` are for the moment something actually needs to change.

The fields each surface carries — and which of them are match surfaces — are in [the entry format](../atlas-init/references/entry-format.md).

## Preconditions

- Inside a git repository — `git rev-parse --show-toplevel` must succeed.

Nothing else is a hard precondition. An atlas that hasn't been scaffolded yet — no `$ATLAS/README.md` — is not a stop condition the way it is for the write-side atlas skills; it's a normal, expected state this skill detects in Step 1 and reports cleanly, because the working skills that call this one as preflight need to skip forward without a scary error when a project has no atlas yet.

## Steps

### 1. Resolve the atlas path

The atlas is at `$REPO_ROOT/.agents/atlas/`, where `REPO_ROOT = $(git rev-parse --show-toplevel)`. If it is missing and the old Claude atlas exists, stop and say "run `/atlas-migrate`". Call the result `$ATLAS`.

- `$ATLAS/README.md` missing → return exactly `no atlas — run /atlas-init` and stop.
- `$ATLAS/README.md` present but `context/`, `vocabulary/`, and `tools/` are all missing or empty → return `atlas is empty — nothing to search` and stop — prefixed with the vision preamble (below) when `vision.md` exists, since the anchor is worth surfacing even over zero entries. A fresh or unused atlas isn't an error — it's just empty.

### 1b. Build the vision preamble

Read `$ATLAS/vision.md` if it exists and compress it to a few lines — the
purpose, the operating philosophy's one-line core, and the hardest boundary or
non-goal. This preamble leads **every** digest this skill returns, regardless
of query — shared understanding is the point, and a vision only surfaced when a
query happens to match it recreates the invisible-entry problem the `trigger`
field warns about.

- `vision.md` missing → the preamble is the single line `no vision — run
  /atlas-vision to capture one`, then the matches as normal.
- The preamble is a summary, never the full doc verbatim — a caller that needs
  more reads `$ATLAS/vision.md` directly, one hop away.
- `vision.md` is **not** an entry: it's never collected in step 3, never
  matched, never returned as a numbered result.

### 2. Parse the invocation

- `/atlas-recall <query>` — everything after the command is free text.
- `/atlas-recall --files <glob>` — everything after `--files` is the file set: one glob, or several paths/globs separated by spaces or commas.
- `/atlas-recall <query> --files <glob>` — both at once. Matches become the union of what each input finds on its own (see Ranking).
- Bare `/atlas-recall` with nothing after it → ask what to search for. At least one of query or files is required; there's no default.
- A caller that isn't a human typing a slash command — another skill invoking this one as its own preflight — passes the same two inputs under different names: a one-line **task** description IS `<query>`, and the union of **touched or to-be-touched file paths** IS the `--files` set. See When downstream skills call below.

### 3. Collect entries

One batched collection pass: for each of `context/`, `vocabulary/`, `tools/`, list every `*.md` file, then parse its frontmatter with `gray-matter` rather than eyeballing YAML across dozens of files by hand. `context/` nests one level deeper — a folder per `kind` — so that listing has to recurse; `vocabulary/` and `tools/` are flat. `credentials/` is never in that list — it isn't an entry surface, it's a single JSON file, and it's never globbed, searched, returned, or quoted, even when a query looks like it's asking for a token. If a user asks where a credential lives, name the file path only (`$ATLAS/credentials/creds.json`) — never its contents. One batched pass costs one command instead of N individual reads:

```ts
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import matter from 'gray-matter'

for (const surface of ['context', 'vocabulary', 'tools']) {
    const dir = join(process.env.ATLAS, surface)
    if (!existsSync(dir)) continue
    const names = readdirSync(dir, { recursive: surface === 'context' })
    for (const name of names.filter((n) => n.endsWith('.md'))) {
        const { data, content } = matter(readFileSync(join(dir, name), 'utf8'))
        console.log(JSON.stringify({
            surface,
            path: join(dir, name),
            ...data,
            firstLine: content.trim().split('\n').filter(Boolean)[0] ?? '',
        }))
    }
}
```

Run with `ATLAS=$ATLAS bun -e '…'` (`gray-matter` reads the frontmatter). A handful of entries is cheap enough to just `Read` each file directly instead — reach for the batched pass once an atlas has grown enough entries that opening each one individually would burn more context than the one dump does.

### 4. Match

Apply the field rules in Match rules per surface below against every collected entry — the query against its surface-appropriate fields, the file set against `appliesTo`.

### 5. Rank

Apply Ranking below. Keep the top matches — 10 is a reasonable default cap; loosen it once real atlas sizes across repos say otherwise. A genuine tie sitting right at the cutoff stays in rather than getting cut to land on a round number.

### 6. Return

Format per Output format below. A real search that finds nothing → return `no matches for "<query>"`, not silence and not a stretched match.

## Match rules per surface

| Surface | Tier 1 — exact / structural | Tier 2 — label substring | Tier 3 — body substring |
|---|---|---|---|
| `context/` | `trigger` matches the query | query vs. `title` | query found in the prose body |
| `vocabulary/` | `term`, `canonical`, or an `avoid` item matches the query | query vs. `term` | query found in the definition |
| `tools/` | `domain` matches the query | query vs. `domain` | query found in the usage notes |

Two structural rules sit outside that table, both folded into Tier 1 because they're exact matches on a field rather than fuzzy text:

- **`relatedTerms` linkage** — a `context/` entry whose `relatedTerms` names a vocabulary slug that itself matched the query, at any tier, is included at Tier 1 too. The link is a real pointer, not a guess: either the query IS the slug, or it matched the vocabulary entry the slug points to.
- **`appliesTo` (files mode only)** — any `appliesTo` glob, on a `context/` or `vocabulary/` entry, that matches a file in the given set. Test with `Bun.Glob` (`new Bun.Glob(pattern).match(filePath)`) — no new dependency, the same runtime the batched pass above runs under. `tools/` entries carry no `appliesTo` field — a domain isn't file-scoped — so `--files` alone never surfaces a tools match.

"Matches the query" means literal case-insensitive equality or containment for a short query — a domain name, a term, a trigger phrase copied close to verbatim. That's deterministic; no judgment needed. For a longer natural-language query — a task description, a full sentence — apply the same tiers by intent: does the query's actual subject match what the field names, even without verbatim overlap? Reserve Tier 1 for a confident call either way; a maybe belongs in Tier 2 or 3, never inflated upward to pad the top of the list.

## Ranking

Sort ascending by tier (1, then 2, then 3). Within a tier:

1. Surface order — `context/`, then `vocabulary/`, then `tools/` — the order every atlas doc already lists them in.
2. Within `context/` matches only, `kind` order — `constraint`, `decision`, `pitfall`, `reference`. `vocabulary/` and `tools/` entries carry no `kind`; they sort by surface alone.
3. Slug, alphabetical — the final, deterministic tie-break once tier, surface, and kind are exhausted.

A query combined with `--files` produces two independent candidate sets — text-tier matches and `appliesTo` matches — unioned before this sort runs, deduplicated by path. An entry landing in both keeps its best (lowest) tier; it doesn't get listed twice.

## Output format

The vision preamble first (step 1b), then one numbered block per match: path (repo-relative), surface, `kind` (context only — omit the field entirely for vocabulary and tools, don't print a bare "none"), and a one-line excerpt synthesized per surface rather than pulled verbatim off the top of the body:

- `context/` — `trigger` verbatim if the entry has one, else the first non-heading line of the body (skip a leading `# {title}` line — it just repeats the path). Append `url:` on its own line when the entry carries one — the link is part of what makes the match useful. Append `tension:` verbatim on its own line when the entry carries one — a match that diverges from the vision must say so in the digest, not only in the file.
- `vocabulary/` — `"<term>" → <canonical>`, plus `(avoid: …)` when that list is short enough to stay on one line.
- `tools/` — `<domain> → <approved>`. `branch-policy` has no `approved`: print `branch-policy → PRs into <prBase>`, plus `releases <from> → <into>` when it has a `release` section.

```
vision: precision-first internal code reviewer — advisory only, silence over
noise; success gated on precision, not coverage. (.agents/atlas/vision.md)

1. .agents/atlas/context/pitfall/convex-http-load-throws.md — context, pitfall
   trigger: when editing convex/http.ts
   Convex swallows module-load throws in http.ts; every httpAction 500s with no logs.

2. .agents/atlas/vocabulary/budget-entry.md — vocabulary
   "budget entry" → subscription entry (avoid: bill, subscription, expense)

3. .agents/atlas/tools/forms.md — tools
   forms → @tanstack/react-form
```

Excerpt only, never the full body. A caller that needs the whole entry reads the path directly — the point of a digest is staying short enough to skim every match at once, not reproducing the atlas inline.

## When downstream skills call

`/implement`, `/diagnose`, `/review`, and `/triage` each call this at their own step 0, before dispatching the real work, with the same two inputs named in Step 2: a one-line task description as `<query>`, and the union of files the work will touch — planned, diffed, or named in the batch — as `--files`. The caller attaches the returned digest, as-is — vision preamble included — to the Global Constraints block every downstream subagent dispatch gets, so an implementer or reviewer subagent sees what the project is optimizing for, which tools are sanctioned, which decisions and pitfalls bound the files it's about to touch, and which vocabulary terms are canonical, without re-deriving any of it.

The clean `no atlas — run /atlas-init` line from Step 1 is deliberately the same shape whether a human typed the command or a skill invoked it as its own preflight — a caller checks for that line and skips forward silently. An atlas is optional; a project that hasn't scaffolded one yet shouldn't block on it.

## Forbidden patterns

- Writing to any atlas file. This skill only reads — `/atlas-update`, `/atlas-modeling`, and `/atlas-tools` own every write path.
- Surfacing a missing atlas as an error. Return the clean `no atlas — run /atlas-init` line so a calling skill can skip Preflight silently, exactly like a missing atlas already behaves everywhere else in the system.
- Dispatching a subagent, or branching on token count, to do the matching. That machinery existed to manage one large merged document; sharded MD is cheap enough to grep directly at any size, so there's nothing left to branch on.
- Returning a match's full body instead of its one-line excerpt. Path + surface + kind + excerpt — a caller reads the file itself when a match is worth more than the excerpt shows.
- Globbing, searching, returning, or quoting anything under `credentials/` — not the file list, not its contents, not even in response to a query that's plainly fishing for a token. A path is the most this skill ever surfaces for that surface.
- Testing `--files` against `tools/` entries. That surface has no `appliesTo` field; a domain isn't file-scoped, and inventing a match there isn't grounded in anything real.
- Inflating a Tier 3 body mention into a Tier 1 claim to pad the result, or fabricating a match when a real search found nothing.
- Dropping a genuine tie at the cutoff just to land on a round number of matches.
- Listing `context/` one level deep. Its entries live in a folder per `kind`, so a non-recursive listing returns nothing and the whole surface silently drops out of every result.
- Skipping the vision preamble because the query didn't touch on it, or returning `vision.md` itself as a numbered match. The preamble is unconditional; the doc is never a search result.
- Prepending `vision.md` verbatim instead of the compressed summary — the digest stays skimmable, and the full doc is one read away.
- Dropping an entry's `tension:` line from its match block — divergence from the vision is part of what makes the match worth showing.
