# Colors

Brand colors, accent colors, neutral palettes, text colors, and default color families.

- Use the project's semantic color tokens. Read the theme to see which exist.
- When you have to pick a new palette, don't default to indigo for the brand or accent color. Use indigo only if the project already does or the user asks for it.
- For new neutrals, don't default to `gray-*` or `slate-*`. Prefer `zinc-*` or `neutral-*`, unless the project already uses gray or slate or the user asks for it.

## Default

- Calm color is the default on every surface: neutral backgrounds and text, with one accent kept for the primary action, links, and the current selection.
- Color carries meaning before decoration. The same token means the same thing everywhere it appears.

## Pivot: more color

Use one of these only when the user asks for it, when the project's atlas records it, or in a mockup that shows options. Each one still uses theme tokens, so add or change tokens in the theme and never write a raw color at a call site.

- **Committed:** one brand color fills large areas, such as a hero, a navigation rail, or a full section, and neutrals carry the rest.
- **Full palette:** three or four colors, each with one named job, such as primary action, secondary area, highlight, and status. Name the job before adding the token.
- **Brand background:** the page background is the brand color, and text and surfaces are tuned to it. Suits a marketing or showcase page; an app surface keeps neutral work areas.
- In dark mode the large brand-colored areas go back to the dark background, as [Dark mode](dark-mode.md) says, and the brand color stays on accents.
- Whichever is chosen, keep the contrast ratios in [Accessibility](accessibility.md), and keep status colors (success, warning, destructive) distinct from the brand color.
- The colors table in the [Catalog](catalog.md) suggests starting values by product type for a mockup.
