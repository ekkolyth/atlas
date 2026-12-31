# Typography

Font weights, line heights, text sizes, heading styles, tracking, text width, and eyebrow text. The shipped `core/frontend/typography.md` rule owns the size and weight scale. These rules sit on top of it.

## Design rules

- Never use `text-xs` for body text, paragraphs, or general page content.
- Never use `font-bold` for headings. Use `font-semibold` or `font-medium`.
- Use `text-balance` on headings and `text-pretty` on paragraph text.
- Add `tracking-tight` to headings larger than `text-xl`, unless the font is a condensed headline font whose tracking is already tight.
- Never use `uppercase` on eyebrow text unless it is set in a monospace font. When it is, always add `tracking-wide`.

## Coding rules

- Constrain text width with `max-w-[*ch]` on the text element. See [Heading groups](heading-groups.md) for the value per size.
- Inter is the default font. Use the official Inter variable font (`InterVariable`) with `font-display: swap`, and turn on OpenType features through `font-feature-settings`, for example `cv02`, `cv03`, `cv04`, `cv11`, `ss01`, `ss03`. See [Font recommendations](font-recommendations.md).
- Read [Custom fonts](custom-fonts.md) whenever you use a custom font.
