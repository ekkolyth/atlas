# The build context is not the repository

In a monorepo, `context: .` hands the builder every workspace in the
repo. A Dockerfile that copies broadly then installs pays for all of
them, on every build, forever.

**The failure shape:**

```dockerfile
COPY package.json lockfile ./
COPY apps apps            # every app in the repo
COPY packages packages    # every package
COPY projects projects    # every project
RUN <package-manager> install
```

Two independent bugs in four lines:

1. **The install layer busts on every repo change.** Any edit anywhere in
   any workspace changes a copied path, so the dependency install re-runs
   even when no dependency changed. Cache cannot help — the layer's inputs
   genuinely differ.
2. **The install resolves every workspace member.** A workspace root
   installs the union of all members' dependencies. One service ends up
   installing every mobile, native, docs and web toolchain in the repo,
   often gigabytes of them.

## Copy manifests first, then source

Split the install into two phases. Only the manifests the service's own
dependency closure needs:

```dockerfile
# --- Phase A: manifests only, so the install layer caches across source edits.
COPY package.json lockfile ./
COPY apps/<service>/package.json apps/<service>/
COPY packages/<dep-a>/package.json packages/<dep-a>/
COPY packages/<dep-b>/package.json packages/<dep-b>/

RUN <package-manager> install

# --- Phase B: source. Edits here never re-run the install above.
COPY apps/<service> apps/<service>
COPY packages/<dep-a> packages/<dep-a>
COPY packages/<dep-b> packages/<dep-b>

RUN <build steps>
```

A workspace member whose manifest is absent is simply skipped by the
resolver, so omitting one is how the closure gets narrowed. That is the
mechanism — it is not a trick.

**It only holds for members matched by a glob.** A workspace the root
manifest names *literally* is a promise the resolver enforces, and its
absence is a hard error rather than a skip:

```
error: Workspace not found "packages/auth/js"
```

Literal entries are normal wherever a package nests below the glob's
depth — `packages/*` does not match `packages/auth/js`, so polyglot
packages get named one by one. Those manifests have to be copied into
every image regardless of whether the service depends on them. Read the
root manifest's workspace list before narrowing a copy set, and copy the
manifest of every non-glob entry.

One narrowing pass broke four images this way at once, and three of them
sat red for days because nothing had triggered a rebuild.

The same shape applies outside JS. Go already has the idiom:

```dockerfile
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN go build -o /app ./cmd/<binary>
```

A `replace` pointing at a local path is the exception: the target has to
exist before `go mod download` can resolve it, so it must be copied
first. Narrow it to the language subdirectory rather than moving it —
copying a whole polyglot package drags its other languages in, and then
an edit on that side busts the module download:

```dockerfile
# ❌ a JS-side edit re-runs go mod download
COPY packages/<dep>/ /packages/<dep>/

# ✅ only the half Go resolves
COPY packages/<dep>/go/ /packages/<dep>/go/
```

## Determine the closure by reading, not guessing

Before narrowing a copy set, read the service's manifest and follow every
first-party dependency to its own manifest, transitively. Then confirm
against the source.

- A string match is not an import. A grep hit inside a comment or a
  disabled block is not a dependency — open the file.
- An import with no matching manifest entry is a real risk: it resolves
  today only because a hoisted install put it in a shared module
  directory. Narrowing the copy set removes it. Either add it to the
  closure or declare it properly.
- Check what the entrypoint runs at runtime, not just what the build
  compiles. A container that shells out to a package manager at start-up
  needs that resolution to still work in the final image.

## Copy the closure into the final stage, not the builder

```dockerfile
# ❌ ships the whole builder tree — every source file, every dependency
COPY --from=builder /app /app

# ✅ only what runs
COPY --from=builder /app/apps/<service> /app/apps/<service>
COPY --from=builder /app/node_modules /app/node_modules
COPY --from=builder /app/packages /app/packages
```

This is usually the single largest win, and it is invisible in the build
log until you read the step timings: a fat final layer shows up as
**exporting layers** and **pushing** rather than as a slow compile. A
whole-tree copy also produces one enormous layer that changes on any
source edit, so the registry can never skip it on push — the transfer cost
is paid in full every single run.

When the final stage genuinely needs a real workspace at runtime, say so
in a comment and keep the broad copy — but still narrow what entered the
builder, so the broad copy is broad over a small tree.
