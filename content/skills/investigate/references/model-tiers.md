# Dispatch policy

Choose **role and tier independently** for every dispatch. Minimize repeated context and retries, not just the price of the model launched. These preferred families resolve against the host's actual available model identifiers:

| Tier | Claude | OpenAI | Job |
|---|---|---|---|
| `fast` | Haiku | Luna | Bounded searches, evidence collection, exact mechanical edits |
| `mid` | Sonnet | Sol | General implementation and repair within a decided contract |
| `frontier` | Opus | Sol | Diagnosis, design, plan review, group/general review, final `/pr-review` and its serious-finding decisions |

## Resolve once per run

Dispatch by family: Opus or Sol at the top, Sonnet or Sol in the middle, Haiku or Luna at the bottom. Never dispatch Fable or Astra unless the user names that model for the dispatch, and never suggest or ask to use them. Stay with the invoking agent's vendor: a Claude agent dispatches Claude models, an OpenAI agent dispatches OpenAI models. The orchestrator itself runs on whatever model the user selected; this policy assigns only the models it dispatches. Any model of that family the host offers is the right one. Versions are not part of this policy — don't choose between them, compare them, or ask about them. Honor explicit user or repo-local overrides. Hosts without these families need an explicit mapping. Pass the model in the tool's model field, not the tier or a sentence in the prompt. A role does not select a model.

Respect host controls: when a full-history fork cannot override models, use a fresh/limited-context dispatch with file pointers. Reasoning effort is separate: honor explicit settings, otherwise leave the host default. Never claim an in-place model switch without host support. Delegate a bounded orchestration decision to the required model when the parent cannot switch.

If the host offers no model of a required family at all, or an explicit override is unavailable, report it and ask for a replacement once; never silently inherit the parent, downgrade review, or loop retries. Reuse the resolved mapping during the run; no separate mapping log is required.

## Choosing by job shape

Tool use alone is not a `fast` task. Running a specified search is bounded; interpreting an ambiguous failure is diagnosis. Lookups return paths, excerpts, search coverage, and uncertainty, not unsupported claims that a capability does not exist. Run trivial commands inline; delegate a useful batch or bounded question. Implementers may make ordinary implementation choices inside the approved behavior and interfaces. New contracts, design changes, or contradictory evidence return to the orchestrator.

## The economics

A tier that needs three attempts costs more than the tier that needs one — in tokens, in wall-clock, and in the reviewer's attention on two wrong drafts. Cheapness is the price of the run that lands, never the price of the run you launch.

Two floors follow from that:

- **Reviewers, final review included, use `frontier`.** A reviewer that misses a defect converts into rework everywhere downstream.
- **Code-writing subagents use `mid`: Sonnet for Claude, Sol for OpenAI.** Implementation, repair, and any other edit go to `mid`, never `frontier`, however hard the task looks. Only an exact mechanical edit may drop to `fast`; a brief saying "make it consistent with the neighbouring module" is a judgement task wearing an implementation task's clothes and stays at `mid`.

## Dispatch hygiene

### Roles

Read available role descriptions and the selected role's instructions. Choose for the work and likely failure, not extension alone: frontend → Frontend Developer; database → Database Optimizer or Database Reliability Engineer; identity → Identity & Access Engineer; review → Code Reviewer or a relevant security/design specialist. Only select roles the host exposes. Use explorer for bounded lookups and worker/general-purpose when no specialist fits.

The SDLC contract owns scope, authority, verification, and output. Specialist preferences must not introduce another workflow, broaden edits, or replace severity labels. If host instruction priority makes the role incompatible, use a compatible general role with a domain brief instead. Assign file ownership and tell workers they share the tree and must preserve others' edits.

Frontend briefs must include the resolved installed `design/SKILL.md` path as required reading, for workers and reviewers alike, per `general-behavior.md` → Frontend work requires `design`. The agent must load the skill and applicable guidelines itself; selecting a frontend role or passing a summary does not satisfy this.

### Briefs and returns

- **Briefs are files, not pasted prose.** Write the brief to a file and give the subagent its path. Briefs and report paths live in the run folder the [logs layout](../../atlas-log/references/logs.md) defines. A pasted brief cannot be re-read, corrected in place, or cited afterwards.
- **Never paste plan text or a prior task's summary into a brief.** Point at the artifact. Pasted context is stale the moment it is pasted, and the subagent cannot tell your paraphrase from the source.
- **Cap the reply, not the work.** Successful workers return status, report path, and one verification line. Reviewers write findings to their assigned report path and return `no findings` plus that path when clean; otherwise counts, severity, and path. Do not repeat reports in chat or create a dispatch timeline.
- **Know the expected return and the fallback before dispatching.** Name what the subagent must hand back and what you will do if it hands back nothing. A dispatch whose failure mode is undefined turns an empty result into a silent gap.
- **Give every dispatch an off-channel proof of life.** Workers create their report at startup and retain verification evidence there. A silent reply is not proof that work stopped: inspect the report and host status before retrying; never duplicate a live worker. Read completed-but-lost reports; retry a confirmed failed dispatch once, then report failure.

For each cited pattern, explain the invariant and assumptions that make it applicable. Examples must be inspected code or labeled proposed new code, never illustrative placeholders. Contracts govern; examples do not mandate line-for-line copying. If the pattern does not fit, escalate rather than invent a substitute.

### Escalation

`NEEDS_CONTEXT` or `BLOCKED` returns three short fields: **contradiction or missing fact**, **evidence**, **decision needed**. Missing context gets context; an ordinary defect gets corrected; repeated misunderstanding or an unsettled contract gets `frontier` judgment, and the code that judgment settles still goes to a `mid` worker. A failed test alone does not justify a stronger model. Resume the same worker on the same task after clarification when supported; use fresh workers for new tasks and fresh reviewers for independence.

When resolving a worker escalation requires a consequential codebase decision, append a few lines to `<run-workspace>/decisions.md`: blocker → evidence (file references) → decision. Append corrections rather than overwriting them. Record neither routine fixes nor model choices, successful tasks, or tool calls. Do not repeat the entry in chat unless the user needs to decide. When workers repeat a misunderstanding, correct the shared brief or pattern before further dispatches; never silently revise approved behavior or automatically add a global rule.
