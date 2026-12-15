---
name: brand-kit
description: "[atlas] use when turning a product idea into an identity board — two marketing-page mockups plus type and color"
---

# Brand Kit

Turns a product idea into one HTML identity board: two marketing-page mockups and a narrow rail of typography and color values. The board is shown in canvas. The structure and rail rules are in [`references/board.md`](references/board.md).

## 1. Take the source input

Treat the user's concept, brief, notes, constraints, references, audience, tone, avoid-list, and attached images as the source input.

- A thin but usable concept is enough. Make careful creative choices for the rest.
- Ask a follow-up only when there is no usable brand, product, company, idea, or concept.
- Keep every user-supplied constraint through the build, especially names, audience, positioning, tone, requested pages, and avoid-list items.

**Attached images are style references only.**

- Take aesthetic direction, composition style, visual density, color atmosphere, type mood, spacing feel, texture, lighting, and layout rhythm from them.
- Never copy their content, logos, wordmarks, brand marks, icons, mascots, product names, readable text, photography subjects, proprietary UI, exact layouts, or artwork.
- Use them as brand content only when the user says they are their own brand asset and asks for that.
- When they conflict with the written concept, the written concept wins.

**Done when** the concept, constraints, and reference qualities are written down, or a follow-up has been asked because no usable concept exists.

## 2. Build the board

1. Read [`references/board.md`](references/board.md) and `../design/SKILL.md`. The board is built by `design`'s guidelines, except that `references/board.md` wins where the two differ, such as the font choice.
2. Choose one aesthetic direction that fits the concept, and the two page mockups.
3. Start canvas per `../canvas/SKILL.md` with `--skill brand-kit` and a run name `<YYYY-MM-DD-slug>`, always as this run's own session. Write one full-document HTML file, `board-v1.html`, that follows `references/board.md`, directly into its `screen_dir`. Use plain blocks for photos.
4. The board keeps its own theme under the design-under-review exception in `../canvas/SKILL.md` §5. Its token prefix rule is in `references/board.md`.

**Done when** the file has the three columns, both mockups, and a rail that holds only what `references/board.md` allows.

## 3. Push it to canvas

Give the user the complete URL and a one-line summary of the board.

**Done when** the user has the URL and the board is the newest file in `screen_dir`.

## 4. Revise

Each revision is a new screen file in `screen_dir`: `board-v2.html`, `board-v3.html`, and so on. Never overwrite an earlier board.

**Done when** the user stops asking for changes. Then stop canvas per `../canvas/SKILL.md`, only the session this run started.
