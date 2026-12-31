# Form controls

Inputs, selects, textareas, checkboxes, radio buttons, toggles, search bars, checkout and auth forms, and input-plus-button combinations. Use the project's form components when they exist; see [Components](components.md).

The snippets below use shadcn-style token names (`bg-primary`, `border-input`, `bg-background`, `bg-muted`, `outline-ring`). They're theme utilities, not stock Tailwind, so read the theme and use its names. An unknown class emits no CSS and no error. With tokens in place the `dark:` color classes aren't needed. A dark-only or light-only site needs no variant classes at all.

## Design rules

- Never pair `shadow-*` with a solid gray border on a form control. Use a ring:

  ```html
  <!-- Don't -->
  <... class="border border-gray-300 shadow-* ..." />
  <!-- Do -->
  <... class="ring-1 ring-black/10 shadow-* ..." />
  ```

- Use `max-w-xs` for a compact, single-purpose form such as login, sign-up, or a one-field input. `max-w-sm` and wider is too spacious for focused UI.
- If a text input's font size is under 16px, add `max-sm:text-base/{lh}` to raise it to 16px on mobile.
- On `<input>` and `<textarea>`, never use `outline-offset-*` on a custom focus ring. Use `outline-offset-0` or omit it. A 2px focus outline is inset with `-outline-offset-1` so it doesn't extend outside the element.
- Never join an input and a button so they share a border. Leave a gap between them, or nest the button visually inside the input.
- Make checkboxes, radios, and toggles larger on mobile and smaller at `sm:`: `size-5 sm:size-4` for checkboxes and radios, `w-11 sm:w-9` for toggles.

## Coding rules

- Give every `<input>`, `<select>`, and `<textarea>` a `name` attribute.
- Give every `<input>`, `<select>`, and `<textarea>` a visible `<label>` linked by `id` and `for`. A placeholder is never the label. Use `aria-label` alone only on a control whose purpose a visible icon or button already shows, such as a search field.
- Give every `<button>` an explicit `type`: `type="submit"` inside forms, `type="button"` elsewhere.
- In ecommerce and checkout forms, group fields under section headings such as "Shipping address" and "Payment".
- Never toggle classes with JavaScript based on input state. Use CSS states and variants only.

## Selects

Use a custom chevron for consistent styling across browsers. Wrap only the `<select>` and the chevron, never the label, in `inline-grid grid-cols-[1fr_--spacing(8)]`. Put `col-span-full row-start-1 appearance-none pr-8` on the `<select>`, and place this SVG chevron after it:

```html
<svg
  viewBox="0 0 8 5"
  width="8"
  height="5"
  fill="none"
  class="pointer-events-none col-start-2 row-start-1 place-self-center"
>
  <path d="M.5.5 4 4 7.5.5" stroke="currentcolor" />
</svg>
```

## Checkboxes

Use a native `<input type="checkbox">` and style every state in CSS. Every class below is required. To center the checkbox with adjacent text, wrap it in an element with `h-lh items-center` and the matching `text-{size}`. Never put `h-lh` on the `inline-grid` wrapper, and never use top margins to align it.

```html
<span class="group inline-grid size-4 grid-cols-1">
  <input
    type="checkbox"
    class="checked:border-primary checked:bg-primary indeterminate:border-primary indeterminate:bg-primary focus-visible:outline-ring col-start-1 row-start-1 appearance-none rounded-sm border border-input bg-background focus-visible:outline-2 focus-visible:outline-offset-2 disabled:bg-muted disabled:checked:bg-muted forced-colors:appearance-auto"
  />
  <svg
    viewBox="0 0 14 14"
    fill="none"
    class="pointer-events-none col-start-1 row-start-1 size-7/8 self-center justify-self-center stroke-primary-foreground group-has-disabled:stroke-muted-foreground"
  >
    <path
      d="M3 8L6 11L11 3.5"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="group-not-has-checked:opacity-0"
    />
    <path
      d="M3 7H11"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      class="group-not-has-indeterminate:opacity-0"
    />
  </svg>
</span>
```

## Radio buttons

Use a native `<input type="radio">`, styled the same way. Center it with text the same way as a checkbox.

```html
<span class="group inline-grid size-4 grid-cols-1">
  <input
    type="radio"
    class="checked:border-primary checked:bg-primary focus-visible:outline-ring col-start-1 row-start-1 appearance-none rounded-full border border-input bg-background focus-visible:outline-2 focus-visible:outline-offset-2 disabled:bg-muted disabled:checked:bg-muted forced-colors:appearance-auto"
  />
  <span
    class="pointer-events-none col-start-1 row-start-1 size-[round(down,40%,1px)] self-center justify-self-center rounded-full bg-primary-foreground group-not-has-checked:opacity-0 group-has-disabled:bg-muted-foreground"
  ></span>
</span>
```

## Toggles

Use a native `<input type="checkbox">`. Use `w-9` as the default width and change only the width to resize. Keep the label or `aria-label` rules above.

```html
<div
  class="group outline-ring has-checked:bg-primary bg-input inset-ring-black/5 dark:inset-ring-white/10 relative inline-flex w-9 shrink-0 rounded-full p-0.5 inset-ring outline-offset-2 transition-colors duration-200 ease-in-out has-focus-visible:outline-2"
>
  <span
    class="aspect-square w-1/2 rounded-full bg-background ring-1 ring-black/5 shadow-xs transition-transform duration-200 ease-in-out group-has-checked:translate-x-full"
  ></span>
  <input type="checkbox" class="absolute inset-0 size-full appearance-none focus:outline-hidden" />
</div>
```
