# General

Markup and root-element rules that apply to every component. Tailwind utility rules, including the authoring conventions for arbitrary values, variants, and `@utility`, live in the `tailwind` skill.

## Markup

- Never apply `text-*` (font size) or `leading-*` (line height) to an inline element such as `<span>`, `<a>`, `<strong>`, `<em>`, or `<code>`. Put them on the containing block element: `<div>`, `<p>`, `<h1>`-`<h6>`, `<li>`, `<td>`.
- Never add a display class that matches the element's default display: no `block` on `<div>`, `<p>`, or `<h1>`-`<h6>`; no `inline` on `<span>` or `<a>`; no `inline-block` on `<input>`, `<button>`, or `<select>`; no `table` on `<table>`. This covers only classes that don't change child layout. `flex`, `grid`, `inline-flex`, and `inline-grid` are never redundant.
- Never put conflicting classes for the same property on one element without a distinguishing variant. No `outline-1 outline-2`, no `outline-black/5 outline-white`. Keep the intended value.
- Add `role="list"` to every `<ul>` and `<ol>` unless a `list-style-*` class such as `list-disc` or `list-decimal` is applied.

## Root and containers

- Apply `antialiased` to the root element.
- Apply `isolate` to the main app container, the element that gets `inert` when a dialog opens. It stops z-index conflicts with portalled elements.
- Put `@import` statements with a remote URL (`http` or `https`) or `url()` at the very top of the CSS file, before `@import "tailwindcss"` and after `@charset` if there is one.
- Add `tabular-nums` to elements that show numbers, especially values that change over time: counters, timers, prices, stats. It stops layout shift as digits update.
