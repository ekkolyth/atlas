---
name: github-ci
description: "[atlas] use when editing a workflow file, Dockerfile, or deploy action, or when a CI run is slower than the work it does"
---

# GitHub CI

Rules for anything that runs in `.github/workflows/`. Pair with
`git-workflow.md` for the git-side operational rules (including the
action-version bump requirement, which is not repeated here).

A CI job that takes ten minutes to do thirty seconds of real work is a
defect, not a fact of life. The two causes, in order of how much they
cost: **an uncached build**, and **a build context far larger than the
thing being built**. Both are cheap to fix and both regress silently, so
they get rules.

To add or review a `docker/build-push-action` step, or when a container build misses its cache: [references/cache-every-container-build.md](references/cache-every-container-build.md).

To write or narrow what a Dockerfile copies, or when a monorepo image builds slowly or ships too much: [references/build-context.md](references/build-context.md).

When a shared package's `build` script also builds a docs site, storybook, or demo app: [references/library-build-script.md](references/library-build-script.md).

## Rebuild only what changed

A push that touches one service must not rebuild the others.

- Gate each build job behind a path filter (`dorny/paths-filter` or
  equivalent) and list the service's own paths plus every first-party
  package in its closure. A closure member missing from the filter means
  a stale image ships.
- Include the Dockerfile, the compose file, the shared deploy action, and
  the workflow file itself in every service's filter. Changing how a
  service is built is a change to that service.

## One workflow per deploy target

Where several services share a deploy target, build them in parallel jobs
and deploy once from a single job that depends on all of them.

- Put the `concurrency` group on the **deploy** job, not the workflow.
  GitHub keeps only one run queued per concurrency group; a workflow-level
  group means a third push can evict a second one that never ran, and a
  service silently never deploys.
- Set `cancel-in-progress: false` on deploys. Cancelling mid-rollout
  leaves the target in a half-updated state.
- A deploy that depends on conditionally-skipped builds must tolerate
  `skipped` while still failing on real failure:

```yaml
if: ${{ always() && !contains(needs.*.result, 'failure') && !contains(needs.*.result, 'cancelled') }}
```

  Plain `needs:` treats a skipped dependency as unmet and the deploy never
  runs; bare `always()` deploys on top of a failed build.

## Verify with timings, not with intent

Per `verification.md`: a CI change is verified when you have read the run.

- Compare job durations before and after, not just green ticks.
- Read per-step timings to find where the time actually goes. `exporting
  layers` and `pushing` mean the image is too big; a slow `RUN install`
  means the cache missed; a slow compile is the only one that is real
  work.
- A second consecutive run is the real cache test. The first run after a
  cache change populates the cache and legitimately looks slow.

## Forbidden

- A `build-push-action` step with no `cache-from`/`cache-to`.
- A `cache-to` line with no `setup-buildx-action` step in the same job —
  it is a no-op that reads as solved.
- Two images sharing one cache `scope`.
- `mode=min` (or an omitted mode) on a multi-stage build.
- Copying whole workspace directories ahead of a dependency install.
- `COPY --from=builder <root> <root>` without a comment justifying why the
  full tree must ship.
- Narrowing a copy set from a guess about the closure instead of from the
  manifests and the source.
- A shared package's `build` chaining a site, storybook, or demo build
  that no consumer of the package ships.
- Copying a whole polyglot package as a local-path `replace` target when
  only one language's subdirectory is resolved.
- Assuming `.dockerignore` inherits `.gitignore`. It does not — a
  git-ignored build output still enters the context unless listed.
- A build job with no path filter in a repo where sibling services have
  them.
- Workflow-level `concurrency` on a workflow that deploys more than one
  service.
- Claiming a build got faster without quoting the two run durations.
