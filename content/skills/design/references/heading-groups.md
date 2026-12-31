# Heading groups

The headline and subheadline at the top of a marketing or landing page section: hero, feature grid, team grid, pricing table, testimonials, CTA. These rules apply to promotional sections only, not to blog posts, articles, documentation, or editorial content.

- Never constrain the width of the heading group's wrapper. No `max-w-*`, no `max-lg:max-w-*`, no width of any kind on the wrapper `<div>`. Constrain each text element on its own with `max-w-[*ch]`, by its text size:

  | Text size | Max width |
  |---|---|
  | `text-base` | `max-w-[56ch]` |
  | `text-lg` | `max-w-[48ch]` |
  | `text-xl` | `max-w-[40ch]` |
  | `text-2xl`-`text-3xl` | `max-w-[40ch]` |
  | `text-4xl` | `max-w-[35ch]` |
  | `text-5xl` | `max-w-[30ch]` |
  | `text-6xl` | `max-w-[24ch]` |
  | `text-7xl` | `max-w-[20ch]` |

  ```html
  <div class="/* never add a max width here */">
    <h2 class="mx-auto max-w-[35ch] text-4xl font-semibold tracking-tight text-balance">…</h2>
    <p class="mx-auto mt-6 max-w-[48ch] text-lg text-pretty text-muted-foreground">…</p>
  </div>
  ```

- Never set a small label above the headline. The headline names its section alone. See [Generic looks](generic-looks.md).
- Left-align the heading group when the subheadline is longer than about 120 characters, roughly three lines when centered.
- **Ask the user** if they request a centered layout and the subheadline is longer than about 120 characters. Offer a shortened rewrite that fits, and center only if they accept it. See the conflict rule in `SKILL.md`.
