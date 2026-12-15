# Icons

SVG icons, inline checkmarks, icon buttons, icon sizing, and alignment with text.

## Design rules

- Never write a raw SVG icon. Import it from the project's icon library. If the project has none, ask the user which library to use, since adding one is a new dependency.
- Never wrap an icon in a decorative container such as a colored square or circle. Use the icon directly.
- Never scale an icon. An icon with `viewBox="0 0 24 24"` is `size-6`, `0 0 20 20` is `size-5`, `0 0 16 16` is `size-4`. If it looks too small, pick a different icon set rather than a bigger size class.
- Use 16px icons (`size-4`) inline with `text-sm` text: checklists, feature items, comparison tables, inline labels. Use 20px icons (`size-5`) only for navigation list icons.
- Align an icon beside a text group (a label plus supporting text) with the first line, using `items-start` or `items-baseline`. Never `items-center` on the group.
- In application UIs (dashboards, settings, admin, sidebar nav, forms), use only the project's icon library at 16px (`size-4`). No 20px or 24px icons.

## Coding rules

- Put `size-{n} h-lh` on an SVG icon to center it with adjacent text. Set the `font-size` on a wrapper instead of using top margins or manual alignment.
- Color a filled icon with `fill-{color}` and a stroked icon with `stroke-{color}`. Never `text-{color}` with `currentColor`, which is a legacy hack.
- For icons inside flex containers, see [Flexbox layout](flexbox-layout.md).
