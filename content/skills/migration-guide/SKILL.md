---
name: migration-guide
description: "[atlas] use when another agent needs instructions to adopt an update in a consuming repo, application, or package"
argument-hint: "[consumer, framework, package, commit, PR, or version range]"
---

# Migration Guide

Write instructions for an agent working in a consuming repository to adopt
an update. Return a self-contained implementation prompt in chat. The user
copies it into another agent's session.

The **source** is the code that changed. The **consumer** is the code that
must adopt the change. The **migration** is the difference between what the
consumer does today and what it must do after the update.

Write from the consumer's perspective. The source implementation is evidence
for the migration, not the subject of the guide.

This skill is read-only. Produce the instructions without executing the
migration, modifying files, installing dependencies, or creating artifacts.

## 1. Establish the migration

Resolve the update and its intended consumer from the user's request and
the current conversation.

| Input | Source of truth |
|---|---|
| "This update", "what we just did" | The changes made in the current session, including committed and uncommitted work |
| Commit or commit range | The specified diff and surrounding implementation |
| Branch or PR | The diff against its merge base |
| Version upgrade | The changes between the consumer's current version and the target version |
| Named feature or API | Its implementation, public interface, tests, and prior behavior |

When the user names a framework, platform, or consumer, restrict the
migration to that target. When the update spans several unrelated changes,
include only those relevant to the requested migration.

Resolve the scope from available evidence before asking the user. Ask one
targeted question when competing interpretations would produce materially
different instructions.

**Done when** the source, the update being adopted, the intended consumer,
and the boundaries of the migration are identified.

## 2. Read the source

Read the implementation behind the update, not just the conversation,
commit message, changeset, or diff.

Compare the previous and current behavior. Follow each changed public
interface through its implementation and callers.

Inspect the applicable surfaces:

- Public exports, import paths, signatures, types, and return values.
- Added, removed, renamed, and deprecated APIs.
- Defaults, option precedence, and explicit overrides.
- Dependencies, peer dependencies, runtime requirements, and compatibility.
- Configuration, environment variables, and initialization order.
- Persisted data, schemas, wire formats, and generated code.
- Runtime boundaries, including client/server and build-time/runtime.
- Tests, examples, documentation, and release metadata.

Account for changes that affect consumers without producing a compiler
error: changed defaults, initialization requirements, stale overrides,
behavioral changes, and assumptions embedded in tests.

Classify each consumer-facing change:

- **Required** — the consumer must change to remain compatible.
- **Adoption** — the consumer must change to receive the requested behavior.
- **Conditional** — the change applies only when a named condition holds.
- **Automatic** — upgrading alone supplies the behavior.
- **Unchanged** — existing usage remains valid and is relevant to the
  migration.

Internal changes with no consumer impact stay out of the guide.

**Done when** every consumer-facing change has a classification, a verified
source, and a clear consequence for the consumer.

## 3. Inspect the consumer

Use the most specific consumer evidence available.

### Consumer repository available

Read the repository's instructions, dependency manifests, lockfiles, and
relevant configuration. Locate the actual integration points and read their
implementations.

Trace usage beyond direct imports:

- Local wrappers, adapters, providers, and re-exports.
- Initialization, registration, middleware, and application entry points.
- Callers, shared types, configuration, and environment parsing.
- Tests, fixtures, mocks, generated artifacts, and runtime probes.
- Other packages or applications using the same integration.

Compare each integration point with the source update. Identify what the
consumer already satisfies, what it must change, and what it must preserve.

Use consumer-relative paths in the guide. Name symbols alongside paths so
the receiving agent can find them if the code has moved.

### Consumer repository unavailable

Derive the migration from the source's public interface and verified usage
examples.

Give the receiving agent precise discovery instructions using package
names, import paths, symbols, configuration keys, and recognizable usage
patterns. Use conditional instructions where the implementation depends
on what it finds.

Present illustrative paths and code as examples, not observations about
the consumer.

### Multiple consumers

Inspect each available consumer independently. A working integration in
one consumer is a reference for another, not evidence that their
implementations match.

When consumers need materially different edits, produce a separate,
self-contained prompt for each. When they share the same migration,
produce one prompt with clearly identified consumer-specific differences.

**Done when** every applicable integration point is mapped to a concrete
edit, an explicit decision to preserve it, or a discovery instruction for
the receiving agent.

## 4. Establish release readiness

Determine how the consumer obtains the update.

Check the package manifest, release metadata, distribution mechanism, and
published version when available. Distinguish the version containing the
implementation from the version currently available to consumers.

- **Published** — name the verified compatible version or version range.
- **Unpublished** — identify the release prerequisite and the export or
  behavior the receiving agent must confirm before proceeding.
- **Workspace or local dependency** — describe the repository's existing
  mechanism for consuming the updated source.
- **Service or API** — identify deployment prerequisites and any required
  rollout order.

Use the consumer's package manager and existing dependency conventions.
Account for catalogs, workspace references, lockfiles, peer dependencies,
and generated clients where applicable.

A changeset, merged PR, or local build does not establish that a release
is available. Never invent a version or assume `latest` contains the update.

**Done when** the receiving agent can determine whether the migration is
ready to execute and how to obtain the required update.

## 5. Specify the edits

Order the migration by dependency. Each step must leave the consumer in
a state that permits the next step.

For every required edit, identify:

1. **Where** — the consumer file and symbol, or how to locate them.
2. **What** — the exact change to make.
3. **Why** — the behavior or incompatibility that requires it, when
   the reason is not obvious.
4. **Preserve** — existing behavior that a straightforward replacement
   could accidentally remove.
5. **Done when** — an observable condition that proves the step is complete.

Use the smallest representation that makes the edit unambiguous:

- A diff for a replacement.
- A code block for a new integration or a change involving several
  coordinated lines.
- A direct instruction for a mechanical edit.
- An explicit condition for an edit that applies only to some consumers.

Code examples must match the verified public interface, including imports,
types, required arguments, and runtime boundaries. Adapt examples to the
consumer's existing conventions when its source is available.

Call out old defaults, compatibility code, and explicit overrides that
would silently prevent the new behavior from taking effect.

Keep the migration focused. Preserve unrelated application behavior,
custom configuration, security controls, error handling, and existing
integrations. Include cleanup only when the migration makes the old code
redundant or incompatible.

Place optional improvements outside the required edits. Omit them unless
the user asked for recommendations.

**Done when** the receiving agent can perform every edit without having
to rediscover a source-side decision or choose between unspecified
implementations.

## 6. Define verification

Derive verification from the behavior the update changes.

Include the applicable checks:

- **Static** — typecheck, lint, formatting, and obsolete usage searches.
- **Build** — package resolution, exports, generated code, and runtime
  boundaries.
- **Regression** — reproduce the original failure or exercise the
  interaction the update changes.
- **Behavior** — exercise the new behavior through the consumer's actual
  integration.
- **Compatibility** — confirm that unaffected behavior and explicit
  overrides still work.
- **Rollout** — account for existing sessions, cached state, persisted
  data, deployment order, and one-time recovery steps.

Name exact commands when verified against the consumer's scripts and
configuration. Otherwise instruct the receiving agent how to discover
the appropriate commands.

Give behavioral checks concrete inputs, actions, and expected results.
A successful build is not evidence that a runtime defect is fixed.

Identify tests and fixtures that encode the previous behavior. Explain
which assertions must change and which must remain.

Distinguish checks already performed in the source from checks the
receiving agent must perform in the consumer. Where verification requires
an unavailable service, credential, environment, or second application,
name that prerequisite and the remaining unverified behavior.

**Done when** every required behavior has a verification method and an
expected result, including the original failure when the update fixes
a defect.

## 7. Write the implementation prompt

Return the prompt directly in chat as a single copyable Markdown block.
Use a fence longer than any code fence inside it.

Address the receiving agent directly. Use imperative instructions. The
receiving agent starts with the consumer repository and this prompt,
without the current conversation or guaranteed access to the source
repository.

Use these sections in order. Omit conditional sections that have no
applicable content.

```markdown
# Migrate <consumer> to <update>

## Objective

<What to implement and the observable behavior the consumer must have
when finished.>

## Background

<Why the update exists, what changed, and the source references needed
to understand it. Include the relevant public contract inline.>

## Scope

<The integration points to change, behavior to preserve, and explicit
boundaries of the migration.>

## Prerequisites

<Required release, dependencies, runtime, configuration, or deployment
order. State how to confirm each prerequisite.>

## Implementation

### 1. <Concrete action>

<Where to make the change, what to change, and the relevant example or
diff. Include conditions and preservation requirements beside the edit
they affect.>

**Done when** <observable completion criterion>.

### 2. <Concrete action>

<Repeat for each dependent change.>

**Done when** <observable completion criterion>.

## Verification

- [ ] <Command or action and its expected result.>
- [ ] <Behavioral regression scenario and its expected result.>
- [ ] <Existing behavior that must remain intact.>

## Rollout

<One-time operational steps, compatibility constraints, deployment order,
and recovery requirements, when applicable.>

## Completion report

Report the files changed, the checks run and their results, and any
remaining blockers or unverified behavior.
```

When the update requires no consumer edits beyond upgrading, say so.
Replace the implementation steps with the upgrade and its verification.

When the consumer already satisfies the migration, report that conclusion
with evidence rather than manufacturing work.

## 8. Check the prompt

Read the finished prompt as an agent opening the consumer repository
for the first time.

- Every required source-side change is accounted for.
- Every named consumer path, symbol, command, and version is verified
  or explicitly identified as something to discover.
- Every code example uses the actual public interface.
- Every conditional edit states its triggering condition.
- Every behavior that must survive the migration is protected by an
  instruction or verification check.
- Every required edit has an observable completion criterion.
- No instruction depends on knowledge held only in the current
  conversation.
- No source-repository paths are presented as consumer-repository paths.
- No secret values, machine-specific absolute paths, or unrelated
  source changes appear in the prompt.

The prompt authorizes the receiving agent to implement the migration
within the stated scope. It grants no additional authority to publish,
deploy, push, or modify unrelated repositories.

**Done when** a fresh agent can execute the migration from the prompt
and the consumer repository alone, or identify the precise prerequisite
that prevents it.

Return only the implementation prompt. No preamble, source-side work
summary, or follow-up question.
