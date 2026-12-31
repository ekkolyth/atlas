# Dark mode

Dark-mode styling, converting a light-only UI, auditing contrast, and dark-mode images and SVGs. Use the theme's semantic tokens, which switch with the theme, and add `dark:` classes only where a token doesn't cover it. The `tailwind` skill has the `dark:` variant pattern.

## Procedure

1. Read the existing UI and the project's Tailwind and theme conventions.
2. Add the dark-mode classes the tokens don't already cover.
3. Audit the page for raster images that need a dark variant: photos, screenshots, product mockups, decorative backgrounds, textures, and rasterized illustrations.
4. List those images for the user. Don't create or edit them.

**Done when** light and dark have both been checked, and every raster image that needs a dark variant is listed.

## Design rules

- Dark mode keeps the same contrast ratios as light mode. It doesn't invert colors.
- Dark mode needn't keep every detail of the light design. It only has to look good.
- Follow the operating system's `prefers-color-scheme` through Tailwind's `dark:`. Add a manual toggle only when the user asks for one.
- A surface that ships in one theme is the user's call. When they ask for one, pick it from where the surface is used: dark for a screen read in a dim room or beside video, light for one read in daylight or printed. Never pick dark because the product is technical.
- Remove shadows in dark mode with `dark:shadow-none`.
- On a dark-only site, add `scheme-only-dark` to `<html>` or the top-level element, so scrollbars, form controls, and `color-scheme` render dark.

## Component rules

- Don't keep large branded or colored panels in dark mode. Use the same background and a light divider between sections.
- Make cards only slightly lighter than the page, with `dark:inset-ring dark:inset-ring-white/5` for definition. Use the theme's card and background tokens for the two surfaces.
- Make decorative quote marks in testimonials very faint, for example `dark:text-foreground/5`.
- Use one heading color in dark mode, the theme's foreground token. Don't mix colors such as dim gray and a brand color.

## Raster images

- Never use CSS filters (`invert`, `brightness`, `contrast`, `opacity`) as the final dark-mode treatment for a raster image. A real dark variant is a separate file.
- When an image needs one, add it to the list for the user, with its path and why.

## SVG

- Style an inline `<svg>` with `dark:*` classes such as `dark:fill-*`, `dark:stroke-*`, and `dark:text-*`.
- For an external SVG used through `<img>`, create a dark version beside the original (`logo.svg` and `logo-dark.svg`). Never substitute CSS filters or opacity for a real dark variant.

## Check

- Check light and dark for contrast, missing variants, and images that still assume a light background.
