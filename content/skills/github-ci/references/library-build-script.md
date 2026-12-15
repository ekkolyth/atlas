# A library's build script must not chain a site build

A shared package's `build` is what every consumer invokes — a service
image, the monorepo task runner, another package's prebuild. If that
script also builds a docs site, a storybook, or a demo app, every one of
those consumers pays for an artifact none of them ship.

The cause is usually a hosting provider whose default build command is
`build`, so the site build got appended there to satisfy it. Fix it at
the provider, not in the shared script: name the site build explicitly in
the deploy config and leave `build` meaning "build the library".

```jsonc
// package.json — build is the library, nothing else
"build": "<bundler>",
"build:site": "<site-generator> build",
```

```jsonc
// the site's deploy config names its own command
"buildCommand": "<package-manager> run build:site",
"outputDirectory": "<site-output>",
```

Before splitting one of these, check what consumes the current output —
a deploy config's output directory, a task runner's declared outputs, a
sibling package's prebuild. Changing what `build` emits without moving
those breaks the deploy silently.
