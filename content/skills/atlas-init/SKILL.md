---
name: atlas-init
description: "[atlas] use when creating an atlas, checking its drift, or recording or finding a vision, context entry, term, or tool"
argument-hint: "[interview | vision | context | vocabulary | tools | cleanup] [topic]"
---

# Atlas init

Creates a project's atlas and makes every later change to it. `/atlas-recall` reads the atlas; this skill writes it.

## Locate the atlas

Run `git rev-parse --show-toplevel`; outside a git repository, stop. The atlas is `$REPO_ROOT/.atlas/`, called `$ATLAS` in every file here. Resolve every path from `$REPO_ROOT`, never from the current folder.

An atlas exists when `$ATLAS/README.md` exists. The directory alone proves nothing, since `atlas sync` writes config and credentials files there. If the README is missing and the old Claude atlas, `.agents/atlas/README.md`, or a `.agents/atlas/credentials/creds.json` that isn't the empty scaffold exists, stop and say "run `/atlas-migrate`". Test the credentials in-shell, never by reading them: `f="$(git rev-parse --show-toplevel)/.agents/atlas/credentials/creds.json"; [ -f "$f" ] && [ "$(tr -d '[:space:]' < "$f")" != '{}' ]` exits 0 only when the file exists and holds more than the empty scaffold.

## Pick the path

Open only the file for the path you are on. Run the scan only when the user asked for an atlas or typed `/atlas-init`; a missing atlas noticed during other work is not a request for one.

| Asked for | Path |
|---|---|
| `/atlas-init`, no atlas yet | [scan](references/scan.md): scaffold, then write entries from existing docs and code, with no questions |
| `/atlas-init`, atlas exists | ask what to record or change, with a rescan as one of the choices, then take the matching path below |
| a rescan of an existing atlas | [scan](references/scan.md), skipping the scaffold |
| `interview` | [interview](references/interview.md): scaffold if needed, then ask about vision, vocabulary, tools, and context |
| `vision [dimension]`, or the project's direction changed | [vision](references/vision.md) |
| `context [title]`, or a decision, pitfall, constraint, or external system to record | [context](references/context.md) |
| `vocabulary [term]`, or a term to pin to one name | [vocabulary](references/vocabulary.md) |
| `tools [domain]`, or an approved tool to look up or record | [tools](references/tools.md) |
| `cleanup`, or a check for entries that no longer match the repo | [cleanup](references/cleanup.md) |

For `vision`, `context`, `vocabulary`, or `tools` with no atlas yet, follow [dirty init](references/dirty-init.md) first, then continue with the write.

Before writing any entry, read [the entry format](references/entry-format.md).

## Scaffold

The scan, the interview, and dirty init all start here when no atlas exists.

```bash
mkdir -p "$ATLAS/context" "$ATLAS/vocabulary" "$ATLAS/tools" "$ATLAS/credentials"
chmod 700 "$ATLAS/credentials"
[ -f "$ATLAS/credentials/.gitignore" ] || echo '*' > "$ATLAS/credentials/.gitignore"
if [ ! -f "$ATLAS/credentials/creds.json" ]; then
    echo '{}' > "$ATLAS/credentials/creds.json"
    chmod 600 "$ATLAS/credentials/creds.json"
fi
```

Then copy [README-TEMPLATE.md](README-TEMPLATE.md) to `$ATLAS/README.md`, byte for byte. It has no placeholders. The project may edit its copy later, so never rewrite an existing one.

Create a kind folder under `context/` only when an entry needs it.

The `.gitignore` in `credentials/` keeps the tokens out of git on every branch in this checkout. It ignores itself, so it never reaches a fresh clone, and the root `.gitignore` still needs its own line.

Then check that the root `.gitignore` covers the folder and git tracks nothing in it:

```bash
git -C "$REPO_ROOT" ls-files -- .atlas/credentials/
git -C "$REPO_ROOT" check-ignore -q .atlas/credentials
```

The first command must print nothing. Git ignores no file it already tracks, so when it lists one, tell the user to run `git rm -r --cached .atlas/credentials/`, which keeps the files on disk, and to rotate any token that was committed. The second must exit 0. It names the folder because the inner `.gitignore` already covers the files, which would hide a missing root line. On exit 1, tell the user to add `.atlas/credentials/` to `.gitignore`. Both have to be right before anything under `.atlas/` is staged.

**Done when** the four folders, `credentials/creds.json`, and `README.md` exist, and the credentials check passes or the user has been told what to run and add.

## On every path

- `credentials/` is the user's to fill in. Never read it, write a value into it, or overwrite `creds.json`.
- Never edit `.gitignore`. Print the lines from [ask about tracking](references/ask-about-tracking.md) for the user to add.
- Skip what a rule file already says, and what a five-minute look at the code shows.
- Only the scan writes entries the user hasn't confirmed, and only under its own limits.
