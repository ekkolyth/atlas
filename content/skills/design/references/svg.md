# SVG

Inline SVG, SVG color, and SVG markup conventions.

- Omit `xmlns` on an inline `<svg>` in HTML or JSX. It is only needed in a standalone `.svg` file.
- Color SVGs with classes (`fill-*`, `stroke-*`, or `text-*` with `fill="currentColor"`), not hardcoded color attributes or inline ternaries. Switch colors with `data-*` or `aria-*` variants or conditional classes.
- Don't combine a `fill="currentColor"` or `stroke="currentColor"` attribute with a `fill-*` or `stroke-*` class on one element, because the attribute conflicts with the class. Use `fill-current` or `stroke-current` to inherit the text color, or drop the attribute when a specific color class sets it.
