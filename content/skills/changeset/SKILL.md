---
name: changeset
description: "[atlas] use when a branch needs its changeset release notes drafted against the base branch and approved before any file is written"
disable-model-invocation: true
---

# Changeset

Write for a teammate upgrading one package. Keep all drafts in chat through step 6. Ask every question through the harness question prompt where there is one, one question per call, numbered per `list-nesting.md`. At each question, stop and wait for an answer.

## 1. Establish the comparison

Read `baseBranch` from `.changeset/config.json`. That branch is `<base>` in every command below. If the repo has no `.changeset/config.json`, say so and stop.

```sh
git --no-pager rev-parse --abbrev-ref HEAD
git --no-pager rev-parse HEAD
git --no-pager merge-base <base> HEAD
git --no-pager diff --name-status --find-renames <base>...HEAD
git --no-pager status --porcelain --untracked-files=all -- .changeset
```

Use only commits since the merge base. Read files with `git --no-pager show HEAD:<path>` and `git --no-pager show <merge-base>:<path>`. Local edits matter only to protect files from overwrites. If the comparison fails, report why and stop. If the diff is empty, say so and stop.

**Done when** you have the branch name, the base branch, both commit IDs and the complete changed-path list.

## 2. Resolve existing notes

Compare `.changeset/` at the two commits. Identify pending changeset Markdown files, excluding documentation and config. Distinguish new or modified notes from unchanged notes inherited from the base branch. Leave inherited notes alone. A deleted note isn't pending.

If the branch has existing notes or local note changes, list paths and committed package bumps, flag local changes separately and ask how to handle them. Offer only choices that leave one note per package, or pause. For a combined note, ask whether to split it or stop. If the user wants to keep it combined, stop rather than adding duplicates. Protect local work: if a proposed edit overlaps it, ask the user to resolve the overlap before writing.

**Done when** there are no such notes or the user has decided how to handle them. This decision isn't approval to write.

## 3. Identify what ships

Read the committed release guidance, `.changeset/config.json` and workspace manifests. Read `git --no-pager diff --find-renames <base>...HEAD -- <paths>` in manageable groups. Trace shared code to each public entry point. Check changes against actual callers, tests and docs on both sides. Skip internal work unless it changes what consumers experience.

For every affected package, recommend a bump independently, even if a note already exists. Follow release policy and precedent, especially before 1.0. Otherwise use patch for fixes, minor for compatible additions and major for breaking changes. Flag assumptions and explain differences from existing bumps.

If nothing warrants a release, explain why and stop.

**Done when** every changed area is accounted for and each releasable package has a supported list of consumer changes and a bump recommendation.

## 4. Draft one note per package

Read [the writing examples](references/writing.md) before drafting. Use a distinct `.changeset/<package>-<topic>.md` path or the agreed existing path. Start each file with YAML between `---` lines containing one quoted manifest package name mapped to its recommended bump. Keep the reasoning outside the file.

If an existing note would duplicate a draft, resolve that with the user first.

**Done when** each package has one complete note that makes sense on its own.

## 5. Read it as a teammate

Check old names against the merge base and replacements, examples and links against HEAD. Compare published peer dependencies and runtime requirements before and after. Keep required install steps and versions in the affected package's note, even when shortening it. Check for platform differences. Read each sentence aloud in your head. Cut anything that doesn't help someone understand the change or act on it.

Aim for one sentence per fix or feature and under 100 words per package. Spend extra words only on required upgrade steps. Replace export lists with one useful example. For long rename lists, show the pattern and exceptions, pointing to a verified migration guide for the full mapping. Skip details about other platforms.

**Done when** every claim has evidence, each consumer change appears once per relevant package and the first sentence tells the reader what matters.

## 6. Ask for approval

Show the branch comparison, each recommended bump with a short reason, and every proposed path and action, including removals. Show the full Markdown with frontmatter for each proposed file. Ask whether to apply this exact plan.

For revisions, show the revised preview and ask again.

**Done when** the user explicitly approves the files and bumps.

## 7. Apply, check and commit

Recheck HEAD, the merge base and affected note paths. If the comparison or any target changed, stop and refresh the preview. Write only approved changeset files and apply only approved removals. Leave versioning and publishing out of this workflow.

Run `changeset status --verbose` with the repo's package manager, and `git --no-pager diff --check -- .changeset`. Take the package manager from the atlas `tools/` entry, else from the manifest's `packageManager` field or the lockfile. Inspect new files separately because Git's diff omits untracked files. Compare the resulting package names and bumps with the approved plan, accounting for inherited notes and dependency bumps.

When the result matches the approved plan, commit the written and removed changeset files with `/commit`. The approval in step 6 covers this commit, so don't ask again. On a discrepancy or a check that couldn't run, leave the files uncommitted and say why.

Report the paths, actual bumps, check results and the commit. Don't claim the plan passed unless it matches.

**Done when** the report lists every written path with its actual bump and the result of each check, and the commit exists or the reason it doesn't is stated.
