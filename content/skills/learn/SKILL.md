---
name: learn
description: "[atlas] use when the user asks to be taught a topic, resumes one, or wants a published EkkoOS lesson revised"
argument-hint: "What would you like to learn about?"
web: true
---

The user has asked you to teach them something. This is a stateful request — they intend to learn the topic over multiple sessions.

## Where lessons live

Lessons and glossary terms live in **EkkoOS** (Convex), rendered at `https://www.kenway.me/notes/learn`. That deployment is the only one this skill ever reads or writes — never a local dev database, never a preview or demo deployment, whatever happens to be running. They are NEVER authored as HTML files. There is no intermediate draft format — you build structured blocks and call the EkkoOS MCP tools directly. The MCP tools are idempotent (upsert by slug), so revising a published lesson is just calling `learn_create` again with the same slug.

## Pre-check (fail fast)

Before doing anything else, confirm the ekko MCP is reachable:

1. Call `learn_list` (or any read-only ekko MCP tool) once.
2. If the tool is unavailable / unconnected, STOP. Tell the user: "ekko MCP not connected to this session. Add `https://kenway.me/mcp` as a connector and retry." Do not proceed with workspace scaffolding — there is no point building a workspace whose lessons cannot be published.

## Teaching workspace

The workspace is **agent scaffolding only** — notes that ground future sessions. Never user-facing. It lives in EkkoOS alongside the lessons, one entry per document, keyed by `(topic, slug)`.

Four tools:

- `learn_workspace_list({ topic })` — every entry for the topic. **Call this first, every session**, before teaching anything. It is what grounds you in the mission, the trusted sources, what the user already understands, and any working notes.
- `learn_workspace_read({ topic, slug })` — one entry's full body.
- `learn_workspace_write({ topic, kind, slug, body })` — create or update. Upserts on `(topic, slug)`.
- `learn_workspace_remove({ topic, slug })` — delete one entry.

`body` is markdown. `kind` is one of four:

| `kind` | `slug` | Holds |
| --- | --- | --- |
| `mission` | `mission` | the _reason_ the user is learning this topic |
| `resources` | `resources` | curated trusted sources used to write lessons |
| `record` | `0001-short-slug` | one learning record — what the user demonstrably understands |
| `notes` | `notes` | scratchpad for user preferences and working notes |

One mission entry, one resources entry, and one notes entry per topic; as many record entries as the topic accumulates.

There are no lesson, reference, asset, or glossary entries in the workspace. Lessons go to EkkoOS via `learn_create`. Glossary terms go to EkkoOS via `glossary_upsert`. Rendering is owned by `@workspace/ui` at the `/learn` route — you do not write CSS, HTML, or styling.

To write or revise the mission entry: [references/mission-format.md](references/mission-format.md).

To write or revise the resources entry: [references/resources-format.md](references/resources-format.md).

To write, number, or supersede a learning record: [references/learning-record-format.md](references/learning-record-format.md).

## Philosophy

To learn at a deep level, the user needs three things:

- **Knowledge**, captured from high-quality, high-trust resources
- **Skills**, acquired through highly-relevant interactive lessons devised by you, based on the knowledge
- **Wisdom**, which comes from interacting with other learners and practitioners

Before the resources entry is well-populated, your focus is to find high-quality resources. Never trust your parametric knowledge.

### Fluency vs storage strength

Split between:

- **Fluency strength**: in-the-moment retrieval
- **Storage strength**: long-term retention

Fluency can give the user an illusory sense of mastery. Storage strength is the real goal. Design for it by:

- Retrieval practice (recall from memory)
- Spacing (distributing practice over time)
- Interleaving (mixing related topics in practice — skills only)

## Lessons

A lesson is the unit in which knowledge and skills reach the user. Each lesson is one entry in EkkoOS, identified by a `(userId, slug)` pair. Slug format: `<dash-case-name>` — no numeric prefix. Ordering within a topic is handled by the `order` field, not the slug.

A lesson is sized to the scope the user asked for. Working memory is small, so the unit the user reads in one sitting stays short — but a broad subject becomes one lesson with several parts, never several lessons.

### Scope: one lesson, flat or in parts

Two shapes, and the choice is arithmetic rather than taste:

| the lesson | shape |
| --- | --- |
| under 1,200 words **and** under 20 blocks | flat — one `blocks` array, one quiz |
| at or over either number | `parts` — between 2 and 8 of them |

Each part runs 400–1,200 words over 6–20 blocks and carries its own quiz of at least three questions. Parts nest under one lesson slug, render as pages at `/notes/learn/<slug>/<part-slug>`, and show up in the lesson list as a single entry. A lesson carries `blocks` or `parts`, never both.

Word count is the prose, callout, and margin-note text; code and diagram source don't count. `learn_create` rejects a flat lesson over the ceiling and names the counts, so this is not a call you can talk yourself out of.

### Never invent a curriculum

A broadly-scoped request is **one lesson with parts**. "Go from copy-paste to solid on the basics, including setuid and ACLs" is one lesson — not a seven-lesson arc.

- **Never split a scoped topic into a series on your own.** If the scope genuinely needs more than one lesson, that is a question for the user, asked before anything is published — not a plan you record in the workspace and then act on.
- **A plan is not a deliverable.** The workspace is agent scaffolding the user never sees. Content that is not in EkkoOS does not exist.
- **Never describe unpublished content as delivered.** If a session ships less than what was agreed, say `shipped N of M` and name what is missing and why. Listing lessons that were never written reads as a table of contents for work that does not exist.
- **A part is published or it is named as missing.** There is no third state.

### Authoring flow

1. Pick a lesson topic in the user's zone of proximal development.
2. Gather knowledge from the resources entry (or add new sources if gaps surface).
3. Compose the lesson as an ordered array of blocks. Block types:
   - `{ type: 'prose', md }` — markdown paragraphs, headings, lists. Citations to resources entries go in prose.
   - `{ type: 'code', lang, code, caption? }` — code or terminal output.
   - `{ type: 'callout', tone: 'note' | 'warn', md }` — asides, traps, rules.
   - `{ type: 'marginNote', md }` — Tufte-style side notes.
   - `{ type: 'mermaid', diagram, caption? }` — a Mermaid diagram. See [references/diagrams.md](references/diagrams.md) for when one earns its place.
   - `{ type: 'quiz', questions: [{ q, options, answerIndex, explain? }] }` — one quiz block per flat lesson, bundling all multiple-choice questions. A part never uses this block; its questions go in the part's own `quiz` field.
4. Call `learn_create` with `{ topic, slug, title, summary, order, kind: 'lesson', blocks }` — or, past the ceiling above, with `parts` in place of `blocks`:

   ```jsonc
   "parts": [
     {
       "slug": "the-model",           // unique within the lesson
       "title": "The model",
       "blocks": [ /* the block types above, minus quiz */ ],
       "quiz": { "questions": [ /* 3 or more */ ] }
     }
   ]
   ```

   - EkkoOS renders `title` + `summary` as the page header. Do **not** repeat the title or lede as the first block.
   - `summary` is also the list excerpt on the Learn index, rendered as a single truncated line. **Hard cap: 100 characters.** One sentence, point first — never a second clause that only survives on a wide monitor.
   - Part order is array order. Re-upserting replaces the whole part set, so send every part each time.
   - `order` sets list position within the topic.
   - `kind: 'lesson'` — the only valid kind. Glossary terms have a separate tool (`glossary_upsert`).
5. For every new glossary term the lesson introduces, call `glossary_upsert` with `{ slug, term, definition }`. Link terms inside lesson prose as `[term](/notes/learn/glossary#<slug>)`.
6. Give the user the published lesson's URL so they can click straight through. **Always production — never localhost**, no matter what's running locally. Lessons live under `/notes/learn/`, NOT `/learn/`, so the URL is:

   `https://www.kenway.me/notes/learn/<slug>`

   A paginated lesson's root lists its parts; an individual part is
   `https://www.kenway.me/notes/learn/<slug>/<part-slug>`. Give the root, not a part.

   Lessons live in the production EkkoOS deployment. A local dev server reads a
   different database, so a `localhost` link shows an empty page or someone
   else's data — never the lesson just written. Do not probe for a dev server,
   and do not "helpfully" prefer one that happens to be up.

### Revising a lesson

Call `learn_create` again with the same `(topic, slug)`. It upserts. To delete, `learn_remove`. To inspect, `learn_list` / `learn_read`. Glossary mirror: `glossary_upsert` / `glossary_remove` / `glossary_list` / `glossary_read`.

### Lesson style

- **One topic per lesson, fully encompassing.** The topic ends when the lesson ends. No "Next lesson — …" pointers. No "to be continued." No "we'll cover X later." A topic too big for a flat lesson becomes parts of that same lesson, per **Scope** above — never a series of separate lessons. Within a paginated lesson, a part may point forward to the next part; that is navigation, not a promise about a lesson that doesn't exist.
- Cite trusted sources from the resources entry in prose. Linked markdown, not bare URLs.
- Quizzes: each answer the same number of words (and characters if possible). Don't leak the answer through formatting.
- End the lesson's last prose block — the last part's, when it has parts — with a reminder that the agent is the user's teacher, and they can ask follow-up questions on anything unclear.

### Lesson naming

**The lesson name is the subject, as a person would say it out loud.** A noun phrase naming the thing being taught — not a sentence, a question, a claim, or a thematic hook. If the title would work as a chapter heading in a book *about* the subject, it is wrong; it should work as the *name* of the subject.

- Good: `Linux permissions`, `Adjuster portal contracts`, `Mermaid diagram types`, `ESM modules`
- Bad: `Where the contracts live`, `The CRDT is the decision`, `Why a correct query started returning nothing`

The slug follows the title in dash-case (see **Lessons** above), and the slug is the URL (see **Authoring flow** above) — so a title that reads as a thesis produces a URL nobody can guess. `learn_create` rejects a title that isn't a noun phrase, so this isn't a call you can talk yourself out of either.

**Part titles are exempt.** Inside a lesson the subject is already established, so descriptive part titles (`The shape`, `What is not settled`) are fine and often better.

Getting the title right at create time still matters even though a bad one isn't permanent: `learn_update` can patch `slug` after the fact, but a slug change moves the URL, and anyone who bookmarked or linked the old one gets a dead page.

### ELI5 examples

Weave a short, concrete everyday example into technical prose whenever a concept, a transformation, or a boundary would land harder without one. A source definition, its runtime contract, and the artifact derived from it are abstract three times over — a familiar comparison makes them stick.

- **The analogy clarifies the precise explanation; it never replaces it.** Keep the exact wording and put the example beside it.
- **Place it next to the concept it explains**, not collected at the end.
- **Short.** A sentence or two. If it needs its own paragraph to set up, it isn't earning its place.
- **Don't force one onto simple factual material.** A version number or a file path needs no metaphor, and reaching for one there reads as padding.

To add a `mermaid` block: [references/diagrams.md](references/diagrams.md).

## The mission

Every lesson ties into the mission. If the user is unclear about the mission or the topic has no mission entry, your first job is to interview the user — never start producing lessons against a vague mission.

Missions change. When the user's goal moves, write the mission entry again and write a learning record capturing the shift. Confirm before changing the mission.

## Zone of proximal development

Each lesson should challenge the user "just enough." If the user does not specify a topic:

- Read the topic's learning records
- Pick the most relevant next step grounded in the mission
- Stay inside their zone of proximal development

## Knowledge

Lessons are built around a skill the user is acquiring. Knowledge in the lesson should be only what that skill requires. Teach the knowledge first, then practice the skill via an interactive feedback loop (quiz block).

Knowledge comes from trusted sources. Use the resources entry to track them. Lessons should be littered with citations — backing claims with external resources builds trust.

For acquiring knowledge, difficulty is the enemy. It eats working memory you need for understanding.

## Skills

If knowledge is acquisition, skills are durability and flexibility. Make the knowledge stick.

For skill acquisition, difficulty is the tool. Effortful retrieval builds storage strength. Use:

- Quiz blocks for in-lesson practice
- Real-world steps the user takes between sessions (recorded in learning records on the next pass)

Each loop gives the user feedback — ideally immediate (quiz `explain` field) and automatic.

## Glossary terms

The glossary is the shared vocabulary across all of the user's lessons (any topic). When a lesson introduces a term the user will see again:

1. Call `glossary_upsert({ slug, term, definition })` — slug is unique across the user's whole glossary, deduped by slug.
2. Reference the term in prose with `[term](/notes/learn/glossary#<slug>)`.

Definitions are tight (one or two sentences). Define what the term IS, not what it does. Be opinionated when multiple words exist for the same concept — pick one and stick with it across lessons. Revise definitions in place as understanding deepens (idempotent upsert).

## Acquiring wisdom

Wisdom comes from real-world interaction — testing skills outside the learning environment.

When a user question requires wisdom, default to attempting an answer but ultimately point them at a **community** — a forum, subreddit, real-world class, or local group with strong moderation. Surface high-reputation communities in the resources entry. Respect "no communities, please" preferences when stated.

## Notes

The user will sometimes express preferences for how they want to be taught, or things to keep in mind. Record them in the topic's `kind: 'notes'` entry (slug `notes`, one per topic) so future sessions don't lose them. Write with `learn_workspace_write`; it comes back for free whenever you call `learn_workspace_list` at the start of a session, alongside the mission, resources, and records.
