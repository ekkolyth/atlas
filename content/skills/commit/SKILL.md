---
name: commit
description: "[atlas] use when the user says 'commit this' or invokes /commit — lint, format, stage, commit; never push"
---

# Commit

One-shot, no prompts: take the files you changed this session, format them, compose a commit message per the project's style, stage by name, commit. `/commit` is the authorization — don't ask the user to confirm anything. Push stays a separate, deliberate user action.

## Pre-checks

- `git status --porcelain` must report changes. Empty working tree → say so and stop.
- Commit to whatever branch you (the agent) are currently on — `git rev-parse --abbrev-ref HEAD`. In a worktree → that worktree's branch. On `main` → `main`. Never switch branches, never create one, never warn about `main`/`master`/`production`, never ask. Push is manual, so any direct commit is trivially reversible; if the user wanted isolation they'd have put you in a worktree.
- Tools used per extension below must be installed; if a needed tool is missing, surface the install command and stop.

## Steps

### 1. Identify _your_ files

The candidate set is **only the files you created or modified in this session** — the work you just did. You already know what that is.

A working tree usually also holds unrelated stuff: other agents' in-progress work, the user's own edits, generated/build drift you happened to trigger. That is **not yours**. Never stage it, never ask about it, never mention it, never make it the user's problem. Don't ask "which of these are mine?" — you know. Don't ask whether to include the rest — you don't. Other changes in the tree are expected and are never a reason to pause the commit.

Build your set from your own edits — the files you wrote with your edit tools this session — **never** from `git status`. `git status` lists everyone's changes; picking from it is how other agents' files end up in your commit. A file you can't tie to an edit you made is not yours, even if it looks related, even if it sits next to your files. After a context compaction, the summary's list of files you changed is your set; nothing else gets added to it.

"Yours" is a **whole-file** call — a file is in your set or it isn't. It never means "only the lines I typed in it." Once a file is yours, _everything_ in it ships, formatter reflow included (step 2).

Use `git status --porcelain` only to confirm the exact paths of files already in your set — never to add to it.

Strip anything in _your_ set that looks like a secret (`.env*`, `*.pem`, `*.p8`, `*credentials*`) — flag those to the user instead of staging.

### 2. Lint + format per extension

| Extension                                       | Action                                                                                                   |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `.ts`, `.tsx`, `.js`, `.jsx`, `.json`, `.jsonc` | `biome check --write <file>`                                                                             |
| `.go`                                           | `goimports -w <file>` then `gofmt -w <file>` (fall back to `gofmt -w` alone if goimports is unavailable) |
| other                                           | no-op                                                                                                    |

Formatters rewrite the **whole file** — reflowed imports, re-wrapped tables, re-indented blocks you never touched. That reformatting is the _point_ of this step and ships with the commit. Do not revert it, `git checkout` it, `git stash` it, or `git add -p` around it to keep only the lines you typed. The user asked for the file formatted — commit it formatted, whole. A big diff after formatting is expected, not a mistake to undo.

Pass only your files to the formatter — never a directory, never `.`. Formatting someone else's file makes it look modified and drags it toward your commit.

`--write` auto-fixes what it can. Fix whatever survives by hand — errors and warnings alike. The gate is the exit code: **`biome check` must exit `0`** on every file you're committing. Diagnostics in files outside your set are not yours: don't fix them, don't report them, don't let them stop the commit.

Never clear a diagnostic by disabling the rule or adding an ignore comment. Anything you genuinely can't fix → surface to the user, stop. Don't commit lint-broken code.

### 3. Optional typecheck

If the touched set includes any `.ts` / `.tsx`, find the workspace(s) owning those files (nearest ancestor with a `package.json` that declares a `typecheck` script). Run the script for each. The workspace check covers every file in it, so read the errors by path: an error in a file in your set → fix it before committing. Errors only in files outside your set → ignore them, don't report them, and commit. The one exception: an error that names a symbol you changed or removed is yours — your edit broke that caller, so fix it and the caller joins your set. A non-zero exit caused only by other people's files is not a blocker.

Skip the typecheck only if the user explicitly says "skip typecheck this time."

### 4. Compose the commit message

Read the repository's enforced format first: the `commit-msg` hook, any `commitlint` config, and the last twenty subjects. Where a repo mandates a shape — Conventional Commits, a ticket-key prefix, a gerrit `Change-Id` — use it; the hook rejects anything else. Otherwise the format is `[scope] short description`:

- `[scope]` — lowercase, optional when nothing fits. In a multi-app monorepo (`apps/*` or `projects/*` with 2+ entries) it names the app or package touched: `[web]`, `[api]`, `[ui]`. In a single-project repo it names the domain: `[deploy]`, `[auth]`, `[cli]` — never just the repo name.
- Description — lowercase, a concrete action and object, no trailing period.

✅ `[ui] rename report field-mapper to field-resolver` · `[messaging] send failed deliveries to the dead-letter queue` · `[deploy] add rollback script`
❌ `[preferences] clarify handler flow and environment` (vague verb, umbrella nouns) · `[preferences] keep queue topology in code` (policy, not a change) · `refactor(ui): rename FieldMapper module for clarity`

Derive the subject from the diff—not the task title, plan, or architecture vocabulary.

1. Finish this sentence in ordinary speech: "This change…"
2. Keep the concrete action and object. Add the required `[scope]`; lowercase it and remove the period.
3. Reject policy statements (`keep queue topology in code`), compressed labels (`dead-letter failed deliveries`), umbrella nouns (`flow`, `handling`, `topology`, `setup`, `environment`), vague verbs (`clarify`, `improve`, `update`, `configure`) that don't say what now happens differently, and file lists.
4. Read the result as something you would say to a teammate. If it sounds like a design note, ticket heading, or generated changelog, rewrite it before committing.

The step is complete only when the subject names what now happens differently without requiring the reader to open the diff. `send failed deliveries to the dead-letter queue` passes; `dead-letter failed deliveries` does not.

Keep the final message to one line unless the _why_ is genuinely non-obvious. Never include attribution, tooling mentions, marketing language, or a Conventional Commits prefix unless the repository enforces one.

Compose the message and commit with it. **Don't** show a draft for approval, **don't** ask "commit with this message?" — `/commit` (or your instructions) already authorized this.

### 5. Stage explicit files

```bash
git add <file1> <file2> ...
```

Stage by name, **whole file** — `git add <file>`. **Never** `git add -A` / `git add .` (sweeps unintended files), and **never** `git add -p` / `-i` on a file that's yours to shave off formatter reflow — the whole formatted file ships (step 2).

### 6. Commit

Always use a HEREDOC so multi-line bodies stay correctly formatted:

```bash
git commit -m "$(cat <<'EOF'
[scope] short description

optional one-line why
EOF
)"
```

If a pre-commit hook fails, **do not amend**. Fix the underlying issue, re-stage, write a new commit. (Per `general-behavior` / `output-discipline`.)

### 7. Verify + report

```bash
git status
git log -1 --oneline
```

Print:

- The commit hash + subject
- The files committed

Nothing else. Don't list, count, or comment on other changes left in the tree.

## Forbidden

- `git push` — never. The user pushes manually.
- `git add -A` / `git add .` — sweeps unintended files.
- `git add -p` / `git checkout <file>` / `git stash` to strip formatter changes out of a file you're committing — the reformat ships whole.
- `--amend` — create a new commit instead.
- `--no-verify` / `--no-gpg-sign` / `-c commit.gpgsign=false` — never bypass hooks or signing.
- `Co-Authored-By` trailers — never, regardless of who or what helped.
- Force-push of any kind — never even propose it.
- Committing while `biome check` exits non-zero on a file in your set, or while typecheck reports an error in a file in your set — fix first.
- Staging a file you didn't edit this session, or picking files from `git status`.
- Mentioning, asking about, or stopping over other changes in the tree, or lint and typecheck failures in files outside your set. Ignore them and commit your work.
- **Asking the user to confirm** the message, the branch, or which files are yours. `/commit` is the go-ahead — stage your own work and commit. Surfacing a "here's my plan, proceed?" instead of committing defeats the entire point of the skill.
