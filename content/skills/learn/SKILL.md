---
name: learn
description: "[atlas] use when the user asks to be taught a topic, resumes one, or wants a saved lesson revised"
argument-hint: "What would you like to learn about?"
---

The user has asked you to teach them something. This is a stateful request — they intend to learn the topic over multiple sessions.

## Where lessons live

Lessons and teaching notes are markdown files in the current repo, under `.atlas/learn/` at the repo root. Outside a git repo, use the current directory as the root. Each topic has one folder, named in kebab-case:

```
.atlas/learn/
├── glossary.md              # terms shared by every topic
└── <topic>/
    ├── mission.md
    ├── resources.md
    ├── notes.md
    ├── records/
    │   └── 0001-short-slug.md
    └── lessons/
        ├── <lesson>.md      # a flat lesson
        └── <lesson>/        # a lesson in parts
            ├── index.md
            └── 01-<part>.md
```

Create a file when you first have something to put in it. The layout of lessons, quizzes, and glossary terms is in [references/lesson-format.md](references/lesson-format.md).

## Teaching notes

The teaching notes ground future sessions. They are written for you, not as reading material for the user. There are four kinds:

| Kind | File | Holds |
| --- | --- | --- |
| `mission` | `mission.md` | the _reason_ the user is learning this topic |
| `resources` | `resources.md` | curated trusted sources used to write lessons |
| `record` | `records/0001-short-slug.md` | one learning record — what the user demonstrably understands |
| `notes` | `notes.md` | scratchpad for user preferences and working notes |

One mission, one resources file, and one notes file per topic; as many records as the topic accumulates.

**Start every session here**, before teaching anything:

1. List the topic folders under `.atlas/learn/`. Reuse the folder that already covers the user's topic, even when they word it differently.
2. Read all of that topic's teaching notes, and list its lessons.
3. With no folder for the topic, it is new: start with [the mission](#the-mission).

To write or revise the mission: [references/mission-format.md](references/mission-format.md).

To write or revise the resources: [references/resources-format.md](references/resources-format.md).

To write, number, or supersede a learning record: [references/learning-record-format.md](references/learning-record-format.md).

## Philosophy

To learn at a deep level, the user needs three things:

- **Knowledge**, captured from high-quality, high-trust resources
- **Skills**, acquired through highly-relevant interactive lessons devised by you, based on the knowledge
- **Wisdom**, which comes from interacting with other learners and practitioners

Before the topic's resources are well-populated, your focus is to find high-quality resources. Never trust your parametric knowledge.

### Fluency vs storage strength

Split between:

- **Fluency strength**: in-the-moment retrieval
- **Storage strength**: long-term retention

Fluency can give the user an illusory sense of mastery. Storage strength is the real goal. Design for it by:

- Retrieval practice (recall from memory)
- Spacing (distributing practice over time)
- Interleaving (mixing related topics in practice — skills only)

## Lessons

A lesson is the unit in which knowledge and skills reach the user. Its slug is its title in kebab-case, with no numeric prefix. The `order` field sets its place within the topic, not the slug.

A lesson is sized to the scope the user asked for. Working memory is small, so the unit the user reads in one sitting stays short — but a broad subject becomes one lesson with several parts, never several lessons.

### Scope: one lesson, flat or in parts

Two shapes:

| the lesson | shape |
| --- | --- |
| the user can read it in one sitting | flat — one quiz at the end |
| anything longer | parts — each one sitting long, with its own quiz of at least three questions |

### Never invent a curriculum

A broadly-scoped request is **one lesson with parts**. "Go from copy-paste to solid on the basics, including setuid and ACLs" is one lesson — not a seven-lesson arc.

- **Never split a scoped topic into a series on your own.** If the scope genuinely needs more than one lesson, that is a question for the user, asked before you write any of it — not a plan you record in the teaching notes and then act on.
- **A plan is not a deliverable.** Content that is not in a saved lesson does not exist.
- **Never describe unwritten content as delivered.** If a session ships less than what was agreed, say `saved N of M` and name what is missing and why. Listing lessons that were never written reads as a table of contents for work that does not exist.
- **A part is saved or it is named as missing.** There is no third state.

### Authoring flow

1. Pick a lesson topic in the user's zone of proximal development.
2. Gather knowledge from the topic's resources, and add new sources if gaps surface.
3. Write the lesson in the layout from [references/lesson-format.md](references/lesson-format.md). Use a diagram where [references/diagrams.md](references/diagrams.md) says one earns its place.
4. Add every new glossary term the lesson introduces, and link it from the prose.
5. Give the user the saved lesson's location so they can open it. For a lesson in parts, give the index, not a part.

### Revising a lesson

Edit the saved lesson in place and keep its slug. Don't write a second copy beside it.

### Lesson style

- **One topic per lesson, fully encompassing.** The topic ends when the lesson ends. No "Next lesson — …" pointers. No "to be continued." No "we'll cover X later." A topic too big for a flat lesson becomes parts of that same lesson, per **Scope** above — never a series of separate lessons. Within a lesson in parts, a part may point forward to the next part; that is navigation, not a promise about a lesson that doesn't exist.
- Cite trusted sources from the topic's resources in prose. Linked markdown, not bare URLs.
- Quizzes: each answer the same number of words (and characters if possible). Don't leak the answer through formatting.
- End the lesson's last prose block — the last part's, when it has parts — with a reminder that the agent is the user's teacher, and they can ask follow-up questions on anything unclear.

### Lesson naming

**The lesson name is the subject, as a person would say it out loud.** A noun phrase naming the thing being taught — not a sentence, a question, a claim, or a thematic hook. If the title would work as a chapter heading in a book *about* the subject, it is wrong; it should work as the *name* of the subject.

- Good: `Linux permissions`, `Adjuster portal contracts`, `Mermaid diagram types`, `ESM modules`
- Bad: `Where the contracts live`, `The CRDT is the decision`, `Why a correct query started returning nothing`

The slug follows the title, so a title that reads as a thesis produces a slug nobody can guess.

**Part titles are exempt.** Inside a lesson the subject is already established, so descriptive part titles (`The shape`, `What is not settled`) are fine and often better.

Get the title right the first time: renaming a saved lesson changes its slug and breaks links to it.

### ELI5 examples

Weave a short, concrete everyday example into technical prose whenever a concept, a transformation, or a boundary would land harder without one. A source definition, its runtime contract, and the artifact derived from it are abstract three times over — a familiar comparison makes them stick.

- **The analogy clarifies the precise explanation; it never replaces it.** Keep the exact wording and put the example beside it.
- **Place it next to the concept it explains**, not collected at the end.
- **Short.** A sentence or two. If it needs its own paragraph to set up, it isn't earning its place.
- **Don't force one onto simple factual material.** A version number or a file path needs no metaphor, and reaching for one there reads as padding.

## The mission

Every lesson ties into the mission. If the user is unclear about the mission or the topic has no mission, your first job is to interview the user — never start producing lessons against a vague mission.

Missions change. When the user's goal moves, rewrite the mission and write a learning record capturing the shift. Confirm before changing the mission.

## Zone of proximal development

Each lesson should challenge the user "just enough." If the user does not specify a topic:

- Read the topic's learning records
- Pick the most relevant next step grounded in the mission
- Stay inside their zone of proximal development

## Knowledge

Lessons are built around a skill the user is acquiring. Knowledge in the lesson should be only what that skill requires. Teach the knowledge first, then practice the skill via an interactive feedback loop (the quiz).

Knowledge comes from trusted sources. Track them in the topic's resources. Lessons should be littered with citations — backing claims with external resources builds trust.

For acquiring knowledge, difficulty is the enemy. It eats working memory you need for understanding.

## Skills

If knowledge is acquisition, skills are durability and flexibility. Make the knowledge stick.

For skill acquisition, difficulty is the tool. Effortful retrieval builds storage strength. Use:

- Quizzes for in-lesson practice
- Real-world steps the user takes between sessions (recorded in learning records on the next pass)

Each loop gives the user feedback — ideally immediate (the explanation with each quiz answer) and automatic.

## Glossary terms

The glossary is the shared vocabulary across all of the user's lessons (any topic). When a lesson introduces a term the user will see again:

1. Add it to the glossary, or reuse the entry it already has.
2. Link the term to its entry where the lesson first uses it.

Definitions are tight (one or two sentences). Define what the term IS, not what it does. Be opinionated when multiple words exist for the same concept — pick one and stick with it across lessons. Revise definitions in place as understanding deepens.

## Acquiring wisdom

Wisdom comes from real-world interaction — testing skills outside the learning environment.

When a user question requires wisdom, default to attempting an answer but ultimately point them at a **community** — a forum, subreddit, real-world class, or local group with strong moderation. Surface high-reputation communities in the topic's resources. Respect "no communities, please" preferences when stated.

## Notes

The user will sometimes express preferences for how they want to be taught, or things to keep in mind. Record them in the topic's `notes` so future sessions don't lose them.
