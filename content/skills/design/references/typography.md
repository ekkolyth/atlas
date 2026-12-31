# Typography

Font weights, line heights, text sizes, heading styles, tracking, and text width. The shipped `core/frontend/typography.md` rule owns the size and weight scale. These rules sit on top of it.

## Design rules

- Never use `text-xs` for body text, paragraphs, or general page content.
- Never use `font-bold` for headings. Use `font-semibold` or `font-medium`.
- Use `text-balance` on headings and `text-pretty` on paragraph text.
- Add `tracking-tight` to headings larger than `text-xl`, unless the font is a condensed headline font whose tracking is already tight.

## Coding rules

- Constrain text width with `max-w-[*ch]` on the text element. See [Heading groups](heading-groups.md) for the value per size.
- Inter is the default font, and it stays the font for app surfaces unless the user asks for another or the project's atlas records one. Use the official Inter variable font (`InterVariable`) with `font-display: swap`, and turn on OpenType features through `font-feature-settings`, for example `cv02`, `cv03`, `cv04`, `cv11`, `ss01`, `ss03`. See [Font recommendations](font-recommendations.md).
- A marketing surface can take another font when the user asks for suggestions or wants options in a mockup. Suggest from [Font recommendations](font-recommendations.md) or the typography table in the [Catalog](catalog.md).
- Read [Custom fonts](custom-fonts.md) whenever you use a custom font.
