#!/usr/bin/env bash
# Versions pending changesets directly on the tip of origin/main and pushes the
# version commit. Needs RELEASE_BOT_NAME and RELEASE_BOT_EMAIL for the author.
#
# Other pushes to main aren't serialized with the release job, so main can move
# between the fetch and the push. A rejected push because main moved is retried
# from the new tip; anything else, or running out of attempts, fails the job so
# the release never runs against an unpushed version commit.
set -euo pipefail

: "${RELEASE_BOT_NAME:?}"
: "${RELEASE_BOT_EMAIL:?}"

max_attempts=3

has_pending_changeset() {
    [ -n "$(find .changeset -maxdepth 1 -name '*.md' ! -name 'README.md' -print -quit)" ]
}

# Hash of the lockfile node_modules was last installed from. The workflow's
# --no-save install ran against the commit it checked out.
installed_lock=$(git hash-object bun.lock)

git config user.name "$RELEASE_BOT_NAME"
git config user.email "$RELEASE_BOT_EMAIL"

for attempt in $(seq 1 "$max_attempts"); do
    git fetch origin main
    # -f discards the version changes a rejected attempt left in the tree
    git checkout -f -B main origin/main
    base=$(git rev-parse HEAD)

    # A newer main can carry dependency changes, and the release builds from
    # this checkout even when nothing is left to version, so link them before
    # either path.
    if [ "$(git hash-object bun.lock)" != "$installed_lock" ]; then
        bun install --no-save
        installed_lock=$(git hash-object bun.lock)
    fi

    if ! has_pending_changeset; then
        echo "no pending changesets"
        exit 0
    fi

    bun run version-packages
    # changeset version bumps package.json but not bun.lock; refresh it so the
    # version commit leaves the lockfile in step.
    # --ignore-scripts: this only re-resolves and saves the lockfile; the
    # earlier --no-save install already linked node_modules. Never --frozen.
    bun install --ignore-scripts

    if git diff --quiet && [ -z "$(git ls-files --others --exclude-standard)" ]; then
        echo "no version changes to commit"
        exit 0
    fi

    # -A, not -a: a package's first bump creates its CHANGELOG.md, which -a
    # would leave behind as untracked
    git add -A
    git commit -m "[atlas] version"

    if git push origin main; then
        exit 0
    fi

    git fetch origin main
    if [ "$(git rev-parse origin/main)" = "$base" ]; then
        echo "push to main failed and main did not move" >&2
        exit 1
    fi
    echo "main moved during attempt $attempt of $max_attempts, versioning again from its new tip" >&2
done

echo "main kept moving; gave up after $max_attempts attempts" >&2
exit 1
