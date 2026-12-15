# Prose content

Raw HTML from markdown, a CMS, or a database, such as blog posts, articles, and documentation, where classes can't go on individual elements.

- Style it with a `.prose` class written in plain CSS, using Tailwind's theme variables (`var(--color-*)`, `var(--text-*)`, `var(--font-weight-*)`, `var(--radius-*)`, `--spacing(*)`, `--alpha()`). If the project already uses the `@tailwindcss/typography` plugin, use that instead.
- Use `@variant dark { … }` and `@variant hover { … }` for dark mode and hover states, and `* + *` for vertical spacing between elements.
- Style every element that can appear in the rendered markup: `h1`-`h6`, `p`, `a`, `ul`, `ol`, `li`, `pre`, `code`, `img`, `strong`, `blockquote`.
- Put the `.prose` class on the container that holds the rendered HTML: `<div class="prose">`.
- Default body text to `var(--text-base)`. Use `var(--text-lg)` or larger only if asked or if the project already does.
- Never set `max-width` inside `.prose`. Constrain the width in the markup with a `max-w-[*ch]` class beside `prose`, such as `<div class="prose max-w-[65ch]">`. Use `60ch`-`90ch`, matched to the site's existing content widths.
- Set the prose body `line-height` to at least `1.75` times the font size, for example `--spacing(7)` for `var(--text-base)`.
- Use `text-pretty` on blog and article titles, not `text-balance`.
- When the article title (`h1`) is sans-serif, use the same sans-serif for all subheadings (`h2`-`h6`). Never mix a sans-serif title with serif subheadings.
