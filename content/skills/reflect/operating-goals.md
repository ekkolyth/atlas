# Why this SDLC works this way

Read this before reflecting on the SDLC. It preserves the design intent from the SDLC refinement session so the user does not have to explain it again. This is the rationale and evaluation lens; linked workflow files own the executable mechanics. If they diverge, report the difference rather than silently choosing a new policy.

## Objective and constraints

The skills already produced dependable work. The user revisited them because they were exhausting a $200/month subscription too quickly. The objective is more correctly completed work within that allowance: cheaper implementers guided by stronger judgment, while preserving rigorous guardrails. Neither shorter instructions nor lower model prices alone demonstrate savings. Context ingestion, output, duplicated work, retries, and human correction all matter. Do not promise subscription savings from API prices or assume every host meters usage identically.

Agents have made baffling decisions despite existing guardrails. Treat that as a central constraint, not a reason to grant workers more discretion to save tokens. The human owns new behavior, contracts, architecture, and unresolved tradeoffs. The orchestrator can settle questions already answered by inspected codebase evidence and guide the worker back to the agreed design.

## Division of work

Role and model tier are separate choices. The specialist supplies relevant expertise; the SDLC owns process, scope, reporting, and completion. Frontend agents must use `design` regardless of role. The [dispatch policy](../investigate/references/model-tiers.md) owns the host mappings: Haiku/Luna for bounded collection and exact operations, Sonnet/Sol for ordinary implementation and repair, Opus/Sol for judgment and every review including the final one. Fable and Astra are off limits unless the user names them; don't suggest or ask for them. Dispatch stays with the invoking agent's vendor. The orchestrator runs on whatever model the user selected; the policy assigns only what it dispatches.

Do not classify every tool call as cheap work: choosing the next diagnostic probe can require judgment. Conversely, ordinary implementation choices within a settled contract should not all require expensive orchestration. One inline lookup can be cheaper than dispatching a researcher. Review whether the allocation reduced rework, not whether every task used the lowest tier.

## Guardrails that must survive optimization

- **Readiness, not paperwork.** `/implement` accepts written artifacts or settled conversation context. The orchestrator captures missing execution context in one compact brief rather than requiring `/spec` and `/blueprint` or reapproval of settled decisions. Workers still receive explicit scope, dependencies, constraints, and verification; both paths use the same dispatch and review gates. Missing decisions block, missing pre-existing files do not. Preserve the brief for resumption and this review, not as a transcript or second design document.
- **Grounded briefs.** The demand for real code examples arose because agents wrote gibberish examples and workers copied them verbatim. It was never intended as line-for-line implementation. Preserve exact behavior, interfaces, constraints, concrete test cases, and inspected examples. State each pattern's invariant and assumptions; label proposed new code. Mismatches escalate instead of producing invented substitutes.
- **Cheap escalation, informed resolution.** Workers return contradiction/missing fact, evidence, and decision needed. Resolve from established patterns when evidence fully determines the answer; otherwise involve the human. Resume the same worker after clarification when its context remains useful. New tasks and independent reviews use fresh agents.
- **Early validation where repetition amplifies mistakes.** Review the first representative use of an unfamiliar pattern before applying it repeatedly. This is an earlier dependency-group boundary, not another mandatory review layer for every task.
- **Protect green checks.** Skipped tests, weaker assertions, stubs, placeholder results, and swallowed errors can manufacture success. Verification must demonstrate the intended behavior. Convention-only repairs use appropriate reference/lint/type checks rather than artificial failing behavioral tests.
- **Agree shapes before dependent work.** New or changed durable models and boundaries are agreed with the human, with concrete shape and evidence retained in the existing design artifact. That agreement does not approve the design or replace producer/consumer runtime proof. Reuse it downstream instead of creating ceremony or duplicate schemas beside authoritative code generation.
- **Reusable diagnostic evidence.** Diagnosis hands repair an executable reproduction and observed failure so a cheaper worker does not rediscover the bug. A regression test must reach the actual triggering interaction; an inadequate seam is a decision to escalate, not permission for shallow coverage or invented architecture. Preserve the original scenario through verification. Ambiguous diagnoses consider competing explanations but test one at a time; obvious failures need no hypothesis quota or diary.
- **Repair the recurring cause.** Repeated worker misunderstandings warrant correcting the shared brief or pattern before more dispatches. Do not keep fixing identical consequences or automatically turn every incident into a global rule.

## Review and repair boundaries

[Implementation](../implement/SKILL.md) has no per-task or group reviews. The complete implementation receives `/pr-review` once with independent hunters and verifiers. General `/review` is not another automatic full-branch pass. Preserve that independence without multiplying reviewers everywhere.

**Review scales with the work.** Today's full flow is the large-work flow; the user regularly runs large implementations at home and smaller ones at work. Group reviews were removed: final review found serious defects in runs the group review had passed, so the group layer added cost without catching what final review missed. Before any hunter is dispatched, the orchestrator makes one scale call from the committed diff and echoes it to the user, who may override it: small (under ~1,000 changed lines, one app or package, no schema, migration, or wire-contract change) gets one combined correctness/standards/design hunter; standard gets separate hunters. The security hunter runs at either scale only when the diff crosses a trust boundary. It found nothing in 7 of 8 sampled runs. The evidence curator runs only on diffs of ~1,000 lines or more.

The [final routing](../implement/references/final-review.md) batches repair by file, never by category: one file has exactly one repair worker. Splitting Minor/Nit and consistency into separate workers was rejected after one run sent three sequential workers to one file for four findings. Important/Critical findings first return to `frontier` judgment: if cited patterns and applicable assumptions completely determine the fix, it joins that file's repair; otherwise bring the human a numbered decision list. `NEEDS_EVIDENCE` is unresolved, not refuted. Repairs execute directly without launching more repair agents or restarting final review; overlapping ownership is sequenced. Subsequent checks target repairs rather than repeating the full adversarial review.

## Keep memory useful and inexpensive

Successful workers return status, report path, and verification result. Clean reviewers say `no findings`; reports hold necessary evidence without duplicating it in chat. Retain enough evidence to verify completion, not a diary of commands or rereads.

External research answers bounded questions from version-applicable primary sources in the existing report, distinguishing evidence from inference. It overlaps only independent work. Review smells remain judgement calls, not documented violations or automatic repair tasks; repo conventions outrank generic heuristics. These refinements improve evidence quality without adding research artifacts, smell checklists, or review stages.

Final hunters need the complete change for recall. Serious-finding verifiers do not: on large diffs, one mid-tier curator reads that package once and gives each verifier a finding-specific diff slice, relevant paths, and the full-package fallback. Focused re-reviews are delta records, not proof tours or copies of inherited queues. Spend output on failures, doubts, and decisions.

The user explicitly rejected a dispatch/model decision timeline. Only record consequential **codebase decisions resolving worker escalations**: blocker → evidence → decision, a few lines in the run's decisions file. No routine successes, model-choice logs, mandatory telemetry, or report-file proliferation. Missing telemetry is a limit on this review, not permission to add it.

## How to conduct the refinement conversation

Reproduce the reasoning process of the original session: understand the goals, inspect how the skills work, compare alternatives against real runs, discuss tradeoffs, and retain the user's corrections. Number suggestions and compare each with current behavior so the user can recognize the change. Distinguish already-agreed policy, failure to follow it, gaps, and genuinely new proposals. State what successful existing practice should stay.

External techniques are inputs to evaluate, not a mandate to copy. The Bun rewrite discussion contributed representative pilots, protecting verification, fixing recurring process errors, and preserving semantics. Its many parallel agents and repeated reviews were not accepted as a subscription-saving recipe. Likewise, a new model or article needs evidence and a clear comparison before changing this policy.

Start with a concise prioritized comparison, then work through choices conversationally, preserving accepted/rejected decisions. Concise output must not erase the causal explanation or force the user to restate these goals. Only ask about a new tradeoff the evidence and recorded preferences cannot settle. Skill edits are a separately authorized step, using `writing-for-agents`; reviewing history is not permission to rewrite the system.
