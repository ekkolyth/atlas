# Catalog

Lookup tables of visual styles, palettes, font pairings, landing page layouts, and suggestions by product type. Open it when the user asks for options, when a mockup needs a starting point, or when a project is pivoting away from the calm default.

## How to use a row

- A row is a suggestion to show the user, never the default. Without a request or a recorded pivot, the calm look, Inter, and the project's existing tokens stay.
- The tables keyed by product type (`colors`, `products`, `ui-reasoning`) say what is common for that kind of product. Offer a row as one option beside the calm default; don't apply it because the product type matches. `products` and `ui-reasoning` cover the same product types and sometimes disagree; show both as options. Not every landing layout they name has a row in `landing`.
- When a row recommends something [Generic looks](generic-looks.md) or a shipped `core/frontend/` rule rules out, such as a glow, glass, a neon accent, or gradient text, leave that part out and keep the rest.
- The `colors` table holds one starting value per theme token role. Put the values in the theme, check them against the contrast ratios in [Accessibility](accessibility.md), and never write one at a call site.
- In the `typography` table, `Overused` is `yes` for a pairing built on a font that appears on a very large share of generated pages. Prefer an unmarked pairing unless the user asks for that font.
- Load a chosen font the way [Custom fonts](custom-fonts.md) says. Inter has its own source, in [Font recommendations](font-recommendations.md).
- What the user picks is a pivot. Record it as `SKILL.md` describes.

## Tables

The files are in `catalog/` beside this file.

| Table | One row per | Holds |
| --- | --- | --- |
| `styles` | named visual style | keywords, colors, effects, what it suits and doesn't, accessibility and performance notes |
| `colors` | product type | a palette with one value per token role |
| `typography` | font pairing | heading and body font, mood, what it suits, the `Overused` mark |
| `landing` | landing page layout | section order, where the main action goes |
| `products` | product type | suggested style, landing layout, dashboard style, things to consider |
| `ui-reasoning` | product category | suggested pattern, style, color and type mood, things to avoid |

## Search

Run `atlas design search <words>` to rank the rows of every table against the words, best first. Each result prints its table, its name, and every filled column.

```sh
atlas design search bakery warm storefront
atlas design search editorial serif --table typography --limit 3
```

- `--table <name>` searches one table.
- `--limit <n>` sets how many rows print. The default is 5.
- Search with the product type, the audience, and two or three words for the feeling the user described.
