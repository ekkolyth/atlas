# Message board

The board exists so an agent that hits work belonging further down the plan has a third move.

The first two are both bad. **Stopping** strands a run over something that usually isn't load-bearing. **Leaving the branch broken** — half a change, a dangling import, a call to something that doesn't exist yet — pushes the mess onto the next agent, who has no idea it was deliberate.

The third move is to **reach forward, take the minimum, and write down what you took.** The board is where that gets written down. Without the record, cherry-picking is worse than either alternative: the agent who owns that task later finds it half-built by someone else, can't tell deliberate work from a mistake, and either duplicates it or clobbers it.

**Location:** `.agents/logs/implement/message-board/`, resolved by `../scripts/message-board`. Beside the run folders, not inside one — the whole point is that a different run reads it.

## Reaching forward

**Planned red takes precedence.** When the brief authorizes red and names the
later owner, finish that task without reaching forward. Only a task expected to
end green may borrow the minimum already-approved later surface needed to stay
green. An unclear or missing contract is an escalation, never reaching forward.

**Take the minimum.** The signature you need to call, not the full implementation. The field you must read, not the whole schema. You are unblocking yourself, not doing someone else's task — and every line past the minimum is a line the real owner has to review, reconcile, or undo.

**Then post it, in the same task.** A cherry-pick you didn't record is the failure this board exists to prevent. Not posting is worse than not reaching forward at all.

## Four rules, three of them structural

- **One post per poster, per task.** The filename comes from the poster's identity (`../scripts/message-board RUN POSTER`), so the budget is spent the moment the file exists. Nothing to remember, nothing to overspend.
- **One file per post.** Never a shared file posters append to — parallel subagents interleave and lose each other's writes.
- **Subagents write; orchestrators read.** A subagent never reads the board. Two agents that can read each other's posts are having a conversation, and a conversation is what this prevents. Information still flows: the orchestrator reads and folds what matters into the next brief.
- **Every post names an artifact** — a path, a symbol, a commit. That keeps it a record of what is in the tree rather than a queue of questions. *"Can I build X now?"* is unpostable by construction.

## Post shape

Write to the path `../scripts/message-board RUN POSTER` prints. `POSTER` is `task-<N>` for an implementer, `review-<group>` for a reviewer, `run` for an orchestrator.

```markdown
---
kind: built | needed | landmine | changed
date: 2026-09-06
from: EKK-40 task 3
owner: task 5            # whose work this was — omit unless kind is `built`
artifact: path/to/thing.ts:40
---

Two or three lines. What you took, how far you took it, what the owner still has to do.
```

**Six lines of body, hard cap.** A fact the next agent acts on in one read. Anything longer is a ticket, a spec, or a question for the user, and posting it here buries the notices that were the right size.

## The kinds

- **`built`** — the cherry-pick record, and the one that matters. You did already-approved work belonging to a named later task or another ticket. Name the `owner`, name the path, and say **how far you went** — the owner needs to know whether they're finishing a stub or reviewing something complete.
- **`needed`** — you wanted something from elsewhere and worked around it instead of building it. Name the shape you needed, so whoever builds it makes it fit more than their own call site.
- **`changed`** — you altered a surface other work depends on: a schema, a route, a shared type, an exported signature. A run in flight against the old shape needs to know.
- **`landmine`** — something here will bite the next agent: a file that lies about what it does, a test that passes for the wrong reason, a generated artifact that looks hand-written.

Nothing else is postable. The closed set is what stops the board becoming a transcript.

## Reading it

**Before dispatching any task, check the board for that task.** A `built` post naming it as `owner` means part of the work is already in the tree — the brief goes out with that fact in it, or the subagent redoes work that exists and the review has two implementations to reconcile.

An orchestrator reads the whole board once at preflight, alongside the atlas digest: glob the directory, read the frontmatter, open what touches the files this run will touch. Carry what's relevant into the Global Constraints block, the same path the digest travels.

**A post is a claim, not a fact.** It was written by an agent mid-task and nothing has verified it since. Check the artifact is still at that path before acting on one — the branch may have moved, or the post may have been optimistic about how far it got.
