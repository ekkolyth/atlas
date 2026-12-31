# Advanced effects

Pushing one part of an existing interface with heavier browser capabilities, such as view transitions, scroll-driven animation, or canvas and WebGL. This is the furthest move away from the calm default, so open it only when the user asks for these effects on a named part.

## Procedure

1. Check the basics of the target first: hierarchy, states, and layout. If they are weak, tell the user and fix them before anything here, because an effect doesn't hide them.
2. Write two or three directions that differ in technique and in how far they go. For each, say what it looks and feels like, its browser support, its performance cost, how much code it takes, and whether it needs a new dependency.
3. **Ask the user** to pick, with each direction's description and costs inside its option. Write no code before the answer.
4. Build the plain version first and make it good on its own. Then add the chosen capability behind a feature check, with a reduced-motion path.
5. Watch it in the browser: timing, easing, and smoothness, on a mid-range phone or with the CPU throttled. Fix and look again until it holds.

**Done when** the user picked the direction, the fallback and the reduced-motion path both work, and the effect stays inside the performance budget in the browser.

## Rules

- Everything outside the named target stays as it is. This changes how an existing feature feels, never what the product does.
- What fits depends on the surface kind. **Marketing** and **showcase**: something to see, such as a scroll-driven reveal, a page transition that carries an element across, or a canvas background that reacts to the pointer. **App** and **docs**: something to feel, such as a dialog that grows out of its trigger, a list of tens of thousands of rows that scrolls smoothly, or a search that never stalls while typing.
- One such moment per page. Two compete, and both lose.
- For transitions, choose from the View Transitions API, `@starting-style`, and spring-based motion.
- For scroll, use scroll-driven animation with `animation-timeline`.
- For rendering beyond CSS, choose from canvas 2D, `OffscreenCanvas`, WebGL, WebGPU with a WebGL fallback, and SVG filters.
- For values CSS can't animate on its own, use `@property` or the Web Animations API.
- For speed, choose from virtual scrolling, Web Workers, and WebAssembly.
- Look up current browser support for the capability before proposing it, and put it in the option.
- Gate every capability behind a feature check such as `@supports` or an API test. Without it, the user gets the plain version from step 4.
- Reduced motion gets a still or near-still version that follows [Motion](motion.md) and [Accessibility](accessibility.md).
- The performance budget is 60 frames per second, and below 50 the effect gets simpler. Create heavy resources only when the target is near the viewport, and pause rendering when it is off screen. [Performance](performance.md) has the rest.
- Sound and device sensors only after the user opts in.
- Use what the project already has installed. A new dependency goes in the direction's description for the user to accept or decline.
- Colors stay the project's semantic theme tokens, including inside a canvas.

## Check

- With the capability unsupported, the target still looks finished.
- With reduced motion on, nothing large moves.
- It holds the frame budget on a mid-range phone.
- Take the effect away. If the target loses nothing, remove it.
- It suits this product and its users.
- Finish with [Polish](polish.md).
