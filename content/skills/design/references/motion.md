# Motion

Transitions and animations on the web: what motion is for, how long it runs, how it eases, what it costs, and the reduced-motion path. Hover styling lives in [Interactivity](interactivity.md). Native motion lives in [iOS](ios.md) and [Android](android.md).

## What motion is for

- Give every animation one of three jobs: it confirms an action (feedback), it shows what changed (state), or it keeps the user oriented while a layout or view changes (continuity). Remove an animation that does none of them.
- In an app, most transitions run 150-250ms and the page loads straight into the task. An app has no page-load sequence and no decorative motion. Docs follow the same rule.
- A marketing or showcase page is static by default: every section is already in place when it scrolls into view. Build one authored moment only when the user asks for it, make it from this product's own content, and build it once rather than repeating one fade on each section.
- Animate one or two elements in a view at most.
- Keep the UI usable while an animation runs. A new action interrupts the animation in progress and sets the new end state directly. Correctness never depends on an animation finishing.

## Timing

| Duration | Use |
|---|---|
| 100-150ms | Feedback right after an action |
| 150-300ms | An ordinary state change |
| 300-500ms | A layout change, an overlay, or a view change |
| 500-800ms | An authored entrance, when one was asked for |

- Make an exit faster than the matching entrance, about two thirds of its duration.
- Pick the duration by how far the element travels and how much the change matters. Feedback that runs long reads as lag.
- Use one set of durations and easings across the project. When the project has motion tokens, use them.

## Easing

- Decelerate an element that arrives (`ease-out`) and accelerate one that leaves (`ease-in`). Use `linear` only for constant-rate motion such as a spinner or a progress bar.
- Motion settles once. Leave out bounce, elastic, and overshoot curves.

## Hover

- Color and background changes on hover are instant. [Interactivity](interactivity.md) owns that rule; the durations above apply to things that move.
- Keep the hovered element still and move a child. Put `group` on the element and the transform on an inner layer, for example `group-hover:-translate-y-0.5`. An element that moves itself slides out from under a pointer near its edge and flickers.
- Hover motion stays inside the element. Its neighbors keep their position and their pointer target.
- A preview that opens on hover waits for the pointer to settle. Put the delay on the hover state only, so that leaving is immediate.

## Cost

- Move, scale, and fade with `transform` and `opacity`. Changes to `width`, `height`, `top`, `left`, and margins force layout and shift the content around them, so express those changes as a transform.
- Blur, filters, masks, and animated shadows are expensive. Keep each to a small, isolated region and confirm it stays smooth on the slowest device the project targets.
- Set `will-change` only while the animation runs.
- Content is visible by default. Write the resting styles as the finished, visible state and add the animation on top, so a script that fails to run still leaves a readable page.
- Stop a looping animation when it is offscreen or its tab is hidden.
- Use CSS transitions and keyframes first. For sequencing or interruption, use the motion library the project already has; a new one is the user's call.

## Reduced motion

- Every animation has a `prefers-reduced-motion` path. Write it with Tailwind's `motion-reduce:` and `motion-safe:` variants.
- Under reduced motion, remove movement (translate, scale, rotation) and go straight to the end state. Keep the opacity and color changes that carry meaning, so that feedback confirming an action stays visible.
- Write the reduced path per animation. A global rule that switches every animation off also removes the feedback.

## Check

- Each animation has a named job, a duration from the table, and a reduced-motion path.
- With scripts disabled, all content is visible.
