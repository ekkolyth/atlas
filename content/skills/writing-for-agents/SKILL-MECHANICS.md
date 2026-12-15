# Skill mechanics

The skill-specific branch of `writing-for-agents`: invocation, the description, router skills, surface fences, and shipping.

## Invocation

- A **model-invoked** skill keeps a description, so the agent can fire it autonomously and other skills can reach it; the human can still type its name. It pays permanent **context load**. A model-invoked skill that is all reference is also a home for reference several skills share. Omit `disable-model-invocation`.
- A **user-invoked** skill sets `disable-model-invocation: true`. Only the human can fire it, so it costs no context load and spends **cognitive load** instead. Its description becomes a human-facing one-line summary.

Pick model-invocation only when the agent or another skill must reach the skill on its own.

Reference two user-invoked skills both need can live in neither, since neither can fire the other. Put it in **external reference**: a plain file any skill can point at.

## The description

- **Canonical shape: `[atlas] use when <explicit use case>`, ≤ 140 chars, YAML-quoted** (the leading `[` reads as a flow sequence unquoted). The prefix distinguishes atlas skills in agents listing many sources; the cap keeps the full set inside every agent's skills budget — Codex truncates when the total overflows. Enforced by `src/skill-descriptions.test.ts`, and applies to user-invoked skills too, since agents load every description regardless of the flag.
- The pointer rules in `writing-for-agents` apply in full.

## Splitting by invocation

Split off a model-invoked skill when a distinct leading word you actually use in prompts should trigger it on its own, or another skill must reach it. The new description is permanent context load, so that reach has to be worth it.

## Router skills

When user-invoked skills multiply past what you can remember, one user-invoked **router skill** names the others and when to reach for each. It can only hint, never fire them.

## Surface fences

Some skills also ship as web prompts (`web: true`, or a sibling `SKILL.web.md`). Where a section is only actionable with a checkout — build commands a web reader cannot run — wrap it in `<!-- repo-only -->` … `<!-- /repo-only -->` rather than forking the skill. Readers in a repo see the section and never the marker; the prompt build drops the block. Fence only what the other surface cannot act on; a genuine difference in behaviour earns a separate variant.

<!-- repo-only -->
## Shipping an edit

Skills are authored in the repo holding the skill **source** and compiled to a build output, which is what agents load. Every write or edit ends in the source repo with:

```sh
<package-manager> run --filter <the skill package> build
```

That rebuilds the output into `packages/atlas/dist/` and nothing else.

The build no longer maintains any checkout. `ekko cfg agents` installs skills and sub-agents under `~`, and `ekko cfg atlas` installs rules into a repo, both from the newest `atlas-*` release.

Other repos receive the release snapshot through those commands, so an edit reaches them only after an `atlas-*` release is published and the command runs there.
<!-- /repo-only -->
