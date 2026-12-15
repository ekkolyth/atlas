# Cache every container build

Every `docker/build-push-action` step needs a cache backend. Without one
the runner starts from an empty layer store on every push and rebuilds
base images, package installs, and native compiles that did not change.

```yaml
- name: Set up Docker Buildx
  uses: docker/setup-buildx-action@v3

- name: Build and push <image>
  uses: docker/build-push-action@v7
  with:
      context: .
      file: ./path/to/Dockerfile
      push: true
      tags: <registry>/<image>:latest
      cache-from: type=gha,scope=<image>
      cache-to: type=gha,scope=<image>,mode=max
```

Non-negotiables:

- **`setup-buildx-action` is required.** `build-push-action` falls back to
  the default `docker` driver when buildx is absent, and that driver does
  not support `type=gha` cache export. A `cache-to` line without a buildx
  step silently does nothing.
- **One `scope` per image.** Two images sharing a scope overwrite each
  other's manifest and both miss. The image name is the obvious scope.
- **`mode=max` for multi-stage builds.** The default (`min`) caches only
  the layers present in the final image, so a builder stage's dependency
  install is never cached — which is the layer you actually wanted. If the
  Dockerfile has more than one `FROM`, use `mode=max`.
- **Budget the cache.** GitHub's Actions cache is limited per repository
  and evicts least-recently-used. Many `mode=max` scopes can thrash. A
  miss degrades to current behaviour rather than breaking, so this is a
  tuning concern, not a correctness one — but if builds stop hitting
  cache, check total cache size before rewriting Dockerfiles. Where the
  budget is genuinely too tight, `type=registry` cache stored beside the
  image has no such limit.
