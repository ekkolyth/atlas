---
name: writing-for-humans
description: "[atlas] use when writing a PR title and body, changelog entry, release notes, ticket, or commit message that a person will read"
---

Reference for the texts a person reads about a change: a PR title and body, a changelog entry, release notes, a ticket, a commit message. `writing.md` is the language standard for all of them. This skill adds what each text is for and the shape that fits it.

## The reader

The reader was not in the session, and reads the text later, in a list of others like it. Each text answers that reader's one question:

| Text | The reader | The question |
| --- | --- | --- |
| Commit message | someone reading `git log` | what does this commit do? |
| PR title and body | someone scanning a PR list | what is this branch for? |
| Changelog entry | someone upgrading the package | does this change affect me, and what do I do? |
| Release notes | someone deciding whether and how to upgrade | what does this release change for me? |
| Ticket | someone picking up the work cold | what is wrong, and why does it matter? |

## For every text

- Write what changes for the reader, taken from the diff or the code. A task title, a plan, or the name of the design is not the change.
- Put the thing the reader has to act on first.
- Say each thing once, in the smallest text that holds it. A commit says what the commit does, the PR what the branch is for, the changelog entry what one change means for a consumer, and the release notes what the whole release means. A longer text links to the shorter ones and does not repeat them.
- Stay inside the size the reference gives. When the content doesn't fit, the unit is too big: split the commit, the PR, or the entry.
- Leave out tool and assistant attribution (`output-discipline.md`), even where a harness suggests a "Generated with" line or a `Co-Authored-By` trailer.

## The references

Read the one for the text being written, before drafting:

- [Commit message](references/commit-message.md)
- [PR title and body](references/pr-title-and-body.md), for a pull request and for a release PR
- [Changelog entry](references/changelog-entry.md), for one change in one package
- [Release notes](references/release-notes.md), for a whole release
- [Ticket](references/ticket.md)
