# Accessibility

Contrast, keyboard use, semantic markup, text alternatives, zoom, and pointer alternatives on the web. Native apps follow [iOS](ios.md) and [Android](android.md).

## Contrast and color

- Body text and placeholder text reach 4.5:1 against their background.
- Large text reaches 3:1. Large means 24px and up, or 19px and up in bold.
- Controls, icons that carry meaning, focus indicators, and chart marks reach 3:1 against what surrounds them.
- Check the computed pair, in every state and in both themes: hover, disabled, selected, text over an image, text on a colored surface. Error and success text reach 4.5:1 too.
- The theme's semantic tokens are built as contrast pairs (`text-foreground` on `bg-background`, `text-muted-foreground` for secondary text). Use the pair. A token faded at the call site loses its ratio; see R7 in [UI checks](ui-checks.md).
- Color is never the only signal. Pair it with text, an icon, a shape, or position: an error has a message as well as a red border, a status has a label as well as a dot, a chart series has a label or pattern as well as a hue.

## Keyboard

- Everything a pointer can do, the keyboard can do.
- Every interactive element shows a visible focus indicator on `focus-visible`. The ring classes live in [Buttons](buttons.md) and [Form controls](form-controls.md).
- Tab order matches the visual order. Get this from source order, with no positive `tabindex`.
- A focused control stays in view. Sticky headers, footers, and banners must leave it uncovered; give the scroll container matching `scroll-pt-*` or `scroll-pb-*`.
- A page with long navigation before its content starts with a skip link to the main content.
- A dialog moves focus inside when it opens, keeps Tab inside it, closes on Escape, and returns focus to the control that opened it. The project's dialog primitive does this; use it.
- Every dialog and multi-step flow has a visible way to cancel or go back.

## Markup

- Use the semantic element before ARIA: `<button>` for an action, `<a>` for navigation, `<nav>`, `<main>`, `<header>`, and `<footer>` for page regions, `<label>` for a field. Add ARIA only for what HTML can't express.
- Headings go in order, one `<h1>` and then `<h2>` to `<h6>` with no level skipped. Choose the level by structure and set the size with classes.
- Every form field has a label, following [Form controls](form-controls.md). A field error is tied to its field with `aria-describedby`.
- A message that appears without a page change is announced: `role="alert"` for an error, `aria-live="polite"` for a status or toast. Announcing it never moves focus.
- Leave paste enabled in every field, including passwords and one-time codes.

## Text alternatives

- A meaningful image has `alt` text that describes what it shows. An image whose subject the nearby text already names takes `alt=""`; see [Images](images.md).
- A control that shows only an icon has an accessible name, through `aria-label` or visually hidden text. Its state, such as pressed or expanded, is exposed as well.
- An icon beside visible text that says the same thing is decorative: hide it with `aria-hidden="true"`.
- A chart has a text summary and a table alternative. See [Charts](charts.md).

## Zoom and text size

- The layout works at 200% browser zoom and with a larger default font size: text stays readable, nothing overlaps, and no content is cut off.
- Leave zoom enabled in the viewport meta tag.
- Size text and spacing from the Tailwind scale, which is in `rem`, so it follows the user's font setting. The shipped `core/frontend/typography.md` rule owns the scale.
- A container grows with its text. Fixed heights on text containers clip enlarged text.

## Motion and pointer

- Every animation has a reduced-motion path. See [Motion](motion.md).
- Content that moves by itself, such as a carousel, has a pause control and stops when it receives focus.
- Any action done by dragging can also be done with single clicks or taps and from the keyboard: reorder buttons beside a draggable list, a number input beside a slider.
- Touch targets follow [Buttons](buttons.md).

## Check

- Tab through the page: every control is reachable, focus is visible and uncovered, and the order matches the layout.
- Check contrast for each text and control color pair, in each theme the project has.
- Zoom to 200% and confirm nothing is clipped or overlapping.
