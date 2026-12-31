# Pricing cards

Pricing tiers, pricing tables, plan comparisons, and emphasized or recommended plans.

- Emphasize a plan with its button styling and optional "Recommended" text. Use "Popular" only when the brief says which plan is chosen most ([Copy tells](copy-tells.md)). Never give the whole card a different background color.
- Make feature checkmarks follow [Icons](icons.md): `size-4 h-lh`, so they center with the text.
- Keep the emphasized card a grid sibling of the others, never a separate section.
- Align the buttons across cards. Put `flex flex-col justify-between` on each card and wrap everything above the button in one `<div>`, so the button sits at the bottom:

  ```html
  <div class="flex flex-col justify-between …">
    <div>
      <!-- name, price, description, features -->
    </div>
    <div>
      <button>Get started</button>
    </div>
  </div>
  ```

- If the emphasized card is taller than its siblings, use CSS grid with explicit rows. Never use negative margins or relative positioning. The gap rows set how far the card pokes out, normal cards sit in the middle row, and the emphasized card spans every row. Scope the rows and columns to a breakpoint, and let the cards stack normally below it:

  ```html
  <!-- Pokes out top and bottom -->
  <div class="{breakpoint}:grid-cols-3 {breakpoint}:grid-rows-[--spacing(6)_1fr_--spacing(6)] grid">
    <div class="{breakpoint}:row-start-2"><!-- normal card --></div>
    <div class="{breakpoint}:row-span-full"><!-- emphasized card --></div>
    <div class="{breakpoint}:row-start-2"><!-- normal card --></div>
  </div>

  <!-- Pokes out top only -->
  <div class="{breakpoint}:grid-cols-3 {breakpoint}:grid-rows-[--spacing(6)_1fr] grid">
    <div class="{breakpoint}:row-start-2"><!-- normal card --></div>
    <div class="{breakpoint}:row-span-full"><!-- emphasized card --></div>
    <div class="{breakpoint}:row-start-2"><!-- normal card --></div>
  </div>
  ```
