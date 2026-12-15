---
name: investigate
description: "[atlas] use when unknowns, unexplained symptoms, or unsettled choices need gathering and resolving as threads"
---

A **thread** is one question, the evidence gathered against it, and a resolution slot — still open, or filled by an answer. Threads are the unit: work is blocked by a countable set of them, and it unblocks as the slots fill.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Name the threads

Split what is unresolved into threads — one question each, each answerable without answering another first. A thread holding two questions resolves half-way and reads as resolved.

Present each thread under a descriptive Markdown heading per `list-nesting`. Questions brought to the user use the ongoing planning sequence; preserve their references on follow-up. Subagent report IDs stay local until the orchestrator presents them. The three fields beneath each heading are labeled bullets, not option letters, always in this order:

- **Status** — `open` or `resolved`, and nothing else.
- **Evidence** — what the system already says, each claim cited as `path/to/file:42` or a primary-source URL with the applicable version. An uncited claim is not evidence; it is a guess wearing evidence's clothes.
- **Resolution** — when resolved, the answer. When open, the single question that would produce it and who owns that question.

Done when every unresolved point in the work sits inside exactly one thread, and no thread holds two questions.

## 2. Route each thread — evidence, then authority

**Evidence.** Ask whether the system can already answer it. Code, schema, migrations, tests, logs, git history, configuration, and docs are all evidence — read them and cite what you find. Most threads that feel like judgement calls are lookups that nobody performed. A thread the evidence settles is resolved on the spot, with the citation as the resolution.

**External research.** Bound the question and relevant dependency/API version before searching. Trace material claims to official docs, source code, specifications, or first-party APIs; distinguish what the source establishes from your inference and what remains unknown. Reuse existing applicable evidence. Save delegated results at the parent's existing workspace report path, with the question, supported answer, citations/version, and unresolved uncertainty; do not add a separate research document beside it. An inline lookup needs no new artifact. Background research is useful only while the parent has independent work; dependent decisions wait for its result. Bounded collection may use `fast`; conflicting evidence and applicability judgments follow the dispatch policy, not the mere presence of a search tool.

**Authority.** Only what evidence cannot settle escalates — a preference, a tradeoff with no right answer, or a fact unavailable from accessible sources. Escalate to the user: one question at a time, your recommendation stated first, through the harness question prompt where there is one (`list-nesting.md`), then wait for the answer. A batch of questions asked at once gets answered as a batch, and the answers arrive shallower than the questions deserved.

Running a thread down through a subagent? Tier choice and dispatch hygiene are in [`references/model-tiers.md`](references/model-tiers.md).

Done when every thread is driven as far as it can go: `resolved` on a citation or a recorded answer from the user, or still `open` because it has been escalated and awaits that answer. A thread set may be delivered with open threads — handed off, reported, carried into another session — provided each open one names the single question outstanding and who owns it. An open thread nobody has routed is the one state that fails this.

## 3. Stop at the answer

Resolving threads does not mutate the codebase. No fix, no refactor, no "while I was in there" — the thread set is the deliverable, and the change it justifies is a separate act the user asks for.

Writing the thread set somewhere, or reading an artifact an earlier stage produced? The artifact contract — what each artifact must contain, and where it goes — is in [`references/artifacts.md`](references/artifacts.md).

Done when the thread set is delivered and the working tree is unchanged.
