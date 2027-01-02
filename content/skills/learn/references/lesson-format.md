# Lesson format

The markdown layout for lessons, quizzes, and glossary terms. All paths are inside `.atlas/learn/`.

## A flat lesson

`<topic>/lessons/<lesson>.md`:

```md
---
title: Linux permissions
summary: Every file has an owner, a group, and nine bits that decide who can touch it.
order: 1
---

# Linux permissions

{Prose, with headings, lists, code, and diagrams. Cite sources as links: [chmod(1)](https://example.com).}

> **Note:** {an aside or a rule}

> **Warning:** {a trap}

{A closing reminder that you are the user's teacher and they can ask about anything unclear.}

## Quiz

{The questions, in the layout below.}
```

- `title` — a noun phrase. The filename is the title in kebab-case.
- `summary` — one sentence, 100 characters at most, point first.
- `order` — the lesson's place within the topic, starting at 1.
- Put a language on every code fence. Diagrams go in a `mermaid` fence.

## A lesson in parts

A folder, `<topic>/lessons/<lesson>/`, holds an `index.md` and one file per part. `index.md` has the same frontmatter as a flat lesson, then the list of parts:

```md
---
title: Linux permissions
summary: Who can touch a file, from the nine basic bits to setuid and ACLs.
order: 1
---

# Linux permissions

1. [The model](01-<part>.md)
2. [Special bits](02-<part>.md)
```

Each part is `NN-<part>.md`, numbered in reading order. It has no frontmatter. It starts with a `# {Part title}` heading and ends with its own `## Quiz`. The closing reminder goes in the last part only.

## Quiz

Multiple choice, with the answer hidden until the reader opens it:

```md
## Quiz

### 1. Which bit lets you enter a directory?

- A. The read bit
- B. The write bit
- C. The execute bit

<details>
<summary>Answer</summary>

**C.** On a directory, execute means permission to pass through it. Read only lists the names.

</details>
```

- Keep the blank lines inside `<details>`, or the markdown in it won't render.
- Say why the answer is right, not only which one it is.
- Vary the letter of the right answer across questions.

## Glossary

One `glossary.md` covers every topic. Each term is a `##` heading, in alphabetical order, with its definition beneath:

```md
# Glossary

## Inode

The record that holds a file's metadata and the location of its data, but not its name.

## Setuid bit

A permission bit that makes a program run as the file's owner instead of the user who started it.
```

Link a term to its heading anchor, which is the heading in lowercase with hyphens for spaces. The link target is relative to the file you are writing:

- From a flat lesson: `../../glossary.md#setuid-bit`
- From a part: `../../../glossary.md#setuid-bit`
