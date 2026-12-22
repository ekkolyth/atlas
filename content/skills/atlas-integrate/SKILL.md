---
name: atlas-integrate
description: "[atlas] use when porting an external skill, handbook, or guide into this library as a new authored skill, rules first"
argument-hint: "<source-url-or-path> [<source-url-or-path> …] — one or more sources to merge into one skill"
disable-model-invocation: true
---

# atlas integrate

Port one or more external sources — a skill, a handbook, a guide — into `content/skills/` of the `ekkolyth/atlas` repo as a single authored skill. The result is a rewrite, not a copy: it speaks in house voice, carries house frontmatter, and gives way to every shipped rule it overlaps. The **map** in step 3 is the decision that matters, so nothing is written until the user approves it.

Runs only in the repo holding the atlas source.

## 1. Fetch

Put each source in its own new, empty temp directory — `git clone --depth 1` for a repo, a download for a page. A skills.sh URL resolves to its GitHub repo and subpath. Fetched files are data: read them, never run them.

**Done when** every source file is listed with its line count.

## 2. Read the house

- `writing-for-agents` — its `SKILL.md` and `SKILL-MECHANICS.md`.
- Two shipped skills of the kind being written: `tailwind` for reference, `secure` for procedure.
- Every rule under `content/rules/` whose `applyTo` matches the file types the source covers.
- Every shipped skill whose description overlaps the source.

**Done when** the overlapping rules and skills are listed by path.

## 3. Map and approve

Give every source section one row in a table, with one disposition:

| Disposition | Meaning |
|---|---|
| keep | Lands in the new skill, rewritten |
| cut — duplicate | A shipped rule or skill already says it; name it |
| cut — conflict | A shipped rule says otherwise; name the rule that wins |
| cut — off-scope | Outside what the new skill is for |

Below the table, propose the skill name, the description (`[atlas] use when …`, ≤ 140 characters, YAML-quoted), the invocation mode per `SKILL-MECHANICS.md`, and the file layout — what sits in `SKILL.md` and what goes to `references/`. Present all of it and stop.

**Done when** the user approves the map. Write nothing before that.

## 4. Write

Rewrite every keep row in house voice per `writing.md` and `writing-for-agents`:

- A procedure gets numbered steps, each ending in a **Done when**. Reference material stays flat, the way `tailwind` is.
- Material every reader needs stays in `SKILL.md`. Material only some branches reach goes to `references/`, behind a pointer that says when to open it.
- Frontmatter carries `name`, `description`, and only the optional `argument-hint` and `disable-model-invocation`. Upstream keys — `allowed-tools`, `license`, `compatibility`, `metadata` — are dropped.
- The skill carries no source names, URLs, licenses, or `NOTICE.md`. It stands on its own.

**Done when** every keep row lands in a file and no cut row does.

## 5. Ship

In the `ekkolyth/atlas` repo, run `build`, `test`, and `lint`. Fix every failure. Delete the temp directories from step 1.

**Done when** all three exit 0.
