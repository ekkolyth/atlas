# Performance

Load speed, layout stability, and rendering cost of UI: images, fonts, animation, long lists, and render work. Framework detail such as data loading, caching, code splitting, and server rendering belongs to the framework's own skill, when one is installed.

## Measure first

- Measure before changing anything, and again after. Find what is slow (first load, an interaction, an animation), what causes it, and who it affects.
- Fix the largest cause first. Leave alone what the measurement shows is already fast.
- Measure on a mid-range phone and a throttled connection as well as a desktop. A fast laptop hides most problems.
- A performance fix keeps behavior and accessibility as they were.

## Targets

| Metric | What it measures | Target |
|---|---|---|
| LCP (Largest Contentful Paint) | When the largest element in the first screen is drawn | under 2.5s |
| INP (Interaction to Next Paint) | The delay between an input and the next frame | under 200ms |
| CLS (Cumulative Layout Shift) | How much content moves after it first appears | under 0.1 |

## Images

- Serve an image at the size it is shown. A 300px slot gets an image near 300px wide per device pixel, through `srcset` and `sizes` or the framework's image component.
- Use a modern format (AVIF or WebP) with compression.
- Lazy-load images below the first screen with `loading="lazy"`. Load the largest image of the first screen eagerly, since it is usually the LCP element.
- Reserve the space before the image loads: set `width` and `height`, or an `aspect-*` class on the frame.

## Fonts

- Text shows at once in a fallback font and swaps when the web font arrives (`font-display: swap`). See [Custom fonts](custom-fonts.md) and [Typography](typography.md).
- Load only the weights and character sets the page uses. Preload only the font the first screen needs.
- Keep the swap from moving the layout: pick a fallback with similar metrics, and add `tabular-nums` to numbers that change, as [General](general.md) says.

## Layout stability

- Reserve space for anything that arrives late: images, embeds, and async content. A skeleton takes the size of what replaces it; see [States](states.md).
- Add new content below or in place of what the user is reading, never above it.

## Animation

- Animate `transform` and `opacity`, and keep blur, filters, and shadows to small regions. [Motion](motion.md) has the full rule.
- Keep the work in one frame under about 16ms. Debounce or throttle handlers for scroll, resize, and typing with the helper the project already has.
- Read layout values first and write styles after. Alternating reads and writes in a loop forces a layout pass on each turn.

## Long lists

- Paginate or virtualize a list that can grow without limit, so the page never renders thousands of rows at once. Use the virtualization the project already has; a new library is the user's call.
- For a long page of static sections, `content-visibility: auto` with a reserved size lets the browser skip offscreen rendering.
- Load data a page at a time and request only the fields the view shows.

## Render cost and scripts

- Start independent requests together and wait for them together. A chain of waits, each blocking the next, is the most common cause of a slow screen.
- Show the page shell first and let each data region load behind its own skeleton.
- Load heavy components only when they are needed: an editor, a chart, a map. Split code by route.
- Load third-party scripts after the page is usable, and remove the ones nothing uses.
- Re-render only what changed. Keep state close to where it is read, pass a component only the fields it uses, and add memoization where a profile shows a slow render.
- The framework's own skill owns how each of these is done in that framework.

## Check

- LCP, INP, and CLS are measured and within target on a throttled mobile profile, or the gap is reported.
- No image, font, or late content moves the layout as it loads.
