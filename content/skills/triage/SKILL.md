---
name: triage
description: "[atlas] use when a pile of reported problems needs grouping into domains, one diagnosis per group"
disable-model-invocation: true
---

A **batch** is the pile you were handed. A **thread** is one thing in it to root-cause. A **group** is the set of threads sharing a domain — and the group, never the thread, is the unit of diagnosis and of hand-off.

Triage owns four stages: ingest the batch, group it, fan the groups out, emit a handoff per group. It owns no investigation methodology of its own — `diagnose` owns that, and triage dispatches it.

**Track this run on the task surface.** Seed it with this skill's steps before the first one and keep exactly one in progress, per `general-behavior.md` → Put the plan on the task surface. A user watching a long run should never have to read the transcript to find out where you are.

## 1. Ingest

Normalise every input into a thread carrying its source, its title, its symptom, and whatever evidence the source already supplied.

- Ticket references → `gh issue view <n> --repo <r>` per reference, folding in labels and comments.
- An audit or another agent's report → one thread per surfaced item.
- A pasted dump → segmented by topic.
- An unfiled problem stated in the prompt → its own thread.

**Done when** every item in the batch is exactly one thread with its source recorded, and no input item is unaccounted for.

## 2. Group

Infer a **domain** for each thread from titles, labels, and symptoms. **Read no code here** — grouping is cheap on purpose, so the user can prune before anything expensive runs. Domains are free-form and named for the area of the system, not for severity.

Post a compact summary: one line per group with its count, each thread's title beneath its group, nothing else. Then ask the user to confirm or rewrite the grouping — rename, split, merge — and to drop any thread or whole group they do not want worked now. Ask per the `list-nesting` rule.

Dropped threads are gone; they appear in no later stage.

**Done when** the user has confirmed the grouping and every surviving thread belongs to exactly one group.

## 3. Investigate

Dispatch `/diagnose` once per group, as a subagent, with the group's threads as its input. Choose the tier by the group's size and risk per [`investigate/references/model-tiers.md`](../investigate/references/model-tiers.md) — a single mechanical thread is not the same job as six threads spanning a subsystem — and follow that reference's dispatch hygiene: the brief is a file, the reply is capped, and the expected return is known before the dispatch goes out.

What each returns is what `diagnose` delivers: a thread set, each thread cited to `path/to/file:42`, and a **diagnosis outcome** — whichever of `diagnose`'s three exits the group took. Only the *specifiable* exit carries a fix-shaped plan; *needs design* and *not fixable here* carry none, and a group is no less finished for that. Do not ask it for a different shape, and do not re-derive root causes yourself.

Groups are independent; run them in parallel. A group whose diagnosis reveals a thread belongs elsewhere gets that flagged for the user in stage 4 — never silently regrouped.

**Done when** every group has returned a thread set and a diagnosis outcome, or has an explicitly recorded failure naming what is missing. No group is still pending, and none returned empty without that being stated.

## 4. Emit

One handoff per group, meeting the **Handoff** contract in [`investigate/references/artifacts.md`](../investigate/references/artifacts.md). It names the group's diagnosis outcome and points at the group's thread set — and, where the outcome was *specifiable*, at its plan.

Before writing a group's handoff, walk the user through it: the root causes as diagnosed, the outcome and the plan's shape where there is one, and any thread flagged for regrouping. The handoff is written after that conversation, not instead of it.

Name the route in the handoff. The outcome decides it, and `diagnose` has already decided the outcome — *specifiable* goes to `/repair` with its plan; *needs design* goes to `/spec` → `/blueprint`, or straight to `/blueprint` when a spec already covers the area; *not fixable here* goes onward as-is to another repository or another person.

Where the project keeps an atlas, invoke `/atlas-update` for the durable findings the diagnoses surfaced — pitfalls, decisions, references — not the ephemeral fix detail the plans already carry.

Never merge domains into one handoff. Related work across groups is a reason to sequence the handoffs, not to fuse them.

**Done when** every surviving group has its own handoff naming that group's outcome and route, each one satisfying the contract with real pointers rather than placeholders, and the user has confirmed each is in a fresh agent before the next is written.

## Warning signs

- Investigating a thread yourself instead of dispatching the group that holds it.
- Reading code during stage 2, before the user has pruned.
- Restating a thread set inside a handoff instead of pointing at it.
- One handoff per thread, or one handoff spanning two domains.
- Applying a fix. Triage dispatches diagnosis and emits handoffs; it changes no code at any stage.
