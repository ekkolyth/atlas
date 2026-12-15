# Custom fonts

Loading a custom font, registering it as a theme variable, and applying it.

- Load a font before using it. Prefer a `<link>` tag in the HTML `<head>`. If there is no `<head>`, put `@import url('…');` at the top of the CSS file.
- Register frequently used fonts in the `@theme` block, for example `--font-display: "Oswald", sans-serif;`. Optionally set `--font-display--font-feature-settings` and `--font-display--font-variation-settings`.
- Register a font used only for headings and display text as `--font-display`, which creates a `font-display` utility. Register body and UI fonts as `--font-sans`. Put `font-display` on headings and `font-sans` on the body.
