# Release notes

Release notes tell someone who uses the product what one release changes for them, and what they have to do to move to it. They are written once per release, from the changelog entries for the release (pending changeset files count), the child PR bodies, and the diff. The changelog stays the full record, so the release notes pick out and group; they do not copy every entry.

Use them for the body of a release PR, and for the release page where the repo's release process publishes written notes.

## Shape

```markdown
<two or three sentences: what this release changes for the people using it>

## Upgrading

1. <a step the reader has to take, with the command>

## Changes

**<area, only when there are more than six changes>**

- <one line per change>
```

- **Opening.** Name the one to three changes a user would notice. No version number and no list of everything; the page title carries the version. When nothing in the release is visible to a user, the opening says so in one sentence and `## Changes` is left out.
- **`## Upgrading`.** Only when moving to this release needs an action: a command to run, a config line to change, a removed command to replace. Number the steps in the order the reader runs them, and say what goes wrong if one is skipped only when that isn't obvious. Omit the heading when there is nothing to do.
- **`## Changes`.** One line per change, starting with the thing the reader uses: "`pr-feedback` now fixes failing CI checks." When there are more than six, group them under a bold label naming the area, such as a command, a package, or a feature. Put removed and renamed things first in their group, each paired with its replacement.

## What goes in

- A change a user can see, has to act on, or would otherwise trip over.
- A removal or rename, always, with what replaces it.

Leave out internal refactors, test and CI work, and a fix for something that never shipped.

## Length

A line in `## Changes` is one sentence. A change that needs a paragraph to explain is an upgrade step, or it belongs in its changelog entry with a link from here. If the notes run past one screen, cut detail before cutting changes: the reader can open the changelog, but can't find a change the notes never named.

## Check

Read only the opening and `## Upgrading`. A reader who stops there must know whether the release affects them and be able to upgrade without breaking anything.
