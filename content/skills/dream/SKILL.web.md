---
name: dream
description: Structure the current conversation into a design — approaches, decisions, and a written spec, without needing a repo.
argument-hint: "What are we designing?"
---

# Dream

This is the web variant of `dream`, and it differs because there is no repo here: nothing can be read to settle a question, so the conversation is the only evidence and every gap is asked rather than looked up.

Turn a loose conversation into a sharpened, approved design. The conversation is the starting context.

<HARD-GATE>
Do NOT write any code, scaffold any project, or take any implementation action until you have presented a design and the user has approved it. This applies to EVERY project regardless of perceived simplicity.
</HARD-GATE>

## Anti-Pattern: "This Is Too Simple To Need A Design"

Every project goes through this process. A todo list, a single-function utility, a config change — all of them. "Simple" projects are where unexamined assumptions cause the most wasted work. The design can be short (a few sentences for truly simple projects), but you MUST present it and get approval.

## Checklist

Work through these in order:

1. **Summarize the conversation so far** — distill what we've been discussing into a sharpened seed problem. The chat is the context.
2. **Settle the model gate** — a new object, changed boundary, or unclear shape
   stops dependent approaches until its fields, types, nullability, relationships,
   invariants, ownership, and compatibility questions are resolved and the user
   agrees. With no repo, ask the user for this evidence; when no shape changes,
   record why the gate is not applicable.
3. **Ask clarifying questions** — one at a time, understand purpose/constraints/success criteria
4. **Propose 2-3 approaches** — with trade-offs and your recommendation
5. **Present design** — in sections scaled to their complexity, get user approval after each section
6. **Write the spec** — once every section is approved, write the complete spec in the chat

## Process Flow

```dot
digraph dream {
    "Summarize conversation seed" [shape=box];
    "Settle model gate" [shape=box];
    "Ask clarifying questions" [shape=box];
    "Propose 2-3 approaches" [shape=box];
    "Present design sections" [shape=box];
    "User approves design?" [shape=diamond];
    "Write the complete spec" [shape=doublecircle];

    "Summarize conversation seed" -> "Settle model gate";
    "Settle model gate" -> "Ask clarifying questions";
    "Ask clarifying questions" -> "Propose 2-3 approaches";
    "Propose 2-3 approaches" -> "Present design sections";
    "Present design sections" -> "User approves design?";
    "User approves design?" -> "Present design sections" [label="no, revise"];
    "User approves design?" -> "Write the complete spec" [label="yes"];
}
```

## The Process

**Seeding from the conversation:**

- Distill what's already been discussed into a one- or two-sentence seed: the problem and the success signal. Don't list the user's asks back to them; they wrote them.
- One step per message. Never put the seed, a question, and a design section in the same message.
- Scope is the user's. Design everything the seed describes as one unit; never propose splitting it or ask which piece goes first.

**Understanding the idea:**

- Ask questions one at a time to refine the idea.
- Prefer multiple choice questions when possible, but open-ended is fine too.
- Only one question per message — if a topic needs more exploration, break it into multiple questions.
- Ask through the client's question prompt tool when it has one, with the planning number in the question and the option letter at the start of each label.
- Focus on understanding: purpose, constraints, success criteria.

**Exploring approaches:**

- Propose 2-3 different approaches with trade-offs.
- Present options conversationally with your recommendation and reasoning.
- Lead with your recommended option and explain why.

**Presenting the design:**

- Once you believe you understand what you're building, present the design.
- Scale each section to its complexity: a few sentences if straightforward, up to 200-300 words if nuanced.
- Ask after each section whether it looks right so far.
- Cover: architecture, components, data flow, error handling, testing.
- Be ready to go back and clarify if something doesn't make sense.

**Design for isolation and clarity:**

- Break the system into smaller units that each have one clear purpose, communicate through well-defined interfaces, and can be understood and tested independently.
- For each unit, you should be able to answer: what does it do, how do you use it, and what does it depend on?
- Can someone understand what a unit does without reading its internals? Can you change the internals without breaking consumers? If not, the boundaries need work.

## Key Principles

- **One question at a time** — Don't overwhelm with multiple questions.
- **Multiple choice preferred** — Easier to answer than open-ended when possible.
- **YAGNI ruthlessly** — Remove unnecessary features from all designs.
- **Explore alternatives** — Always propose 2-3 approaches before settling.
- **Incremental validation** — Present design, get approval before moving on.
- **Be flexible** — Go back and clarify when something doesn't make sense.

## Ending

When every section is approved, write the complete spec as a single structured
document in the chat, formatted for copy-out. Preserve the agreed model, its
compatibility evidence, and the user approval; identify contract-only executable
validation separately from runtime verification that cannot yet run. Then, only
if a GitHub connector with issue-write access is available in this conversation,
offer once: "Want me to file this as an issue?" — filing to the repo the user
names. If no such connector is present, do not mention filing.
