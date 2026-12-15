# Section layout

Page sections, constrained containers, centered versus left-aligned layouts, section padding, and stacked content.

- A left-aligned section aligns to the page container's edge. Don't narrow it with `max-w-*` plus `mx-auto`. Set the max width at page level and constrain inner content separately.
- Align containers that take the same share of the width across stacked sections. A half-width card grid and a half-width split below it share column edges, so use the same grid definitions and gaps and the edges line up as you scroll.
- Don't put a narrower `max-w-*` on a grid or list that fills its container. A feature grid or icon list that spans the constrained width lines up with the page edges and doesn't float in the middle. Nested `max-w-*` is fine for self-contained units that should feel bounded: pricing cards, forms, comparison tables, centered media.
- Build a constrained page section from two elements. The outer one holds the background and vertical padding. The inner one holds the max width, centering, and horizontal padding:

  ```html
  <... class="{vertical-padding}">
    <... class="{max-width} mx-auto {horizontal-padding}">
      ...
    </...>
  </...>
  ```

  Do this for every section of a landing page, so content edges align as you scroll.
