# Surfaces

Cards, wells, borders, dividers, white space, and recessed backgrounds, and the choice between them.

## Choosing a treatment

- Don't default to cards on a tinted background. Prefer content directly on the page background, or a card with just a `border` on that background.
- Choose by information hierarchy. White space alone for tightly related items. Subtle borders or dividers for sibling content that needs separation. Wells (recessed backgrounds, the theme's muted token) for secondary or nested content. Cards with a border or shadow for standalone, interactive, or very distinct items.
- Use the lightest separation that works: white space first, then a divider, then a card. Never jump straight to cards.
- Reserve cards for content that is independently interactive (clicks through) or of a fundamentally different type.
- Use subtle top borders or vertical dividers for sibling items in a shared context: stat grids, metric rows, dashboard KPIs.
- White space alone is enough when the content has built-in contrast, such as large numbers over small labels or bold headings over body text.
- Draw dividers with bare `border` or `divide-*` in the theme's border color. If the default feels too heavy, change the theme token. Don't add per-call opacity or ad-hoc colors. See the `tailwind` skill's Borders section.

## Divider-separated items

- Middle items get equal padding on both sides of the divider (`px-*`). The first item in a row gets only `pr-*` and the last only `pl-*`. For horizontal dividers, the first item gets only `pb-*` and the last only `pt-*`.
- When the column count changes at a breakpoint, reset the padding for the new first and last items. A four-column grid that becomes two columns makes items 1 and 3 row starts (no `pl-*`) and items 2 and 4 row ends (no `pr-*`). Override with responsive prefixes such as `sm:pl-0` or `lg:pr-0`.
- Reconfigure the dividers at every breakpoint where columns change, with `nth-child`: two columns use `[&:nth-child(2n)]:border-l-*`, four columns use `[&:not(:nth-child(4n+1))]:border-l-*`. When collapsing to one column, remove the vertical dividers and put `border-t-*` on every item except the first.
