# Tables

Data tables, comparison tables, table headings, row dividers, and scrolling tables.

## Design rules

- Never use uppercase in table headings. Use sentence case.
- Never let a table heading wrap. Add `whitespace-nowrap` to `<th>`.
- Never put a table in a container or card. Place it directly on the background.
- Divide rows with horizontal lines only. No vertical lines and no outer border.
- Make the table fill its container with `w-full`.
- Hide the headings with `sr-only` when the column content is self-explanatory, usually in tables of two or three columns.

## Responsive wrapper

When all the columns won't fit on a small screen, wrap the table in two `<div>`s:

- The outer div is `overflow-x-auto whitespace-nowrap` with negative margins. The horizontal margins cancel the page container's padding, such as `-mx-4 sm:-mx-6 lg:-mx-8`. The vertical margin is always `-my-2`.
- The inner div is `inline-block min-w-full align-middle` with horizontal padding that matches the container's padding, plus `py-2`.
- Match the negative margins and the padding to the container padding the page really uses.

```html
<!-- Assumes container padding of px-4 sm:px-6 lg:px-8 -->
<div class="-mx-4 -my-2 overflow-x-auto whitespace-nowrap sm:-mx-6 lg:-mx-8">
  <div class="inline-block min-w-full px-4 py-2 align-middle sm:px-6 lg:px-8">
    <table>
      …
    </table>
  </div>
</div>
```
