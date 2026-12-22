---
name: tanstack-table
description: "[atlas] use when building or reviewing a @tanstack/react-table datagrid — columns, sorting, row models, or a v8→v9 migration"
ecosystem: react
---

# TanStack Table

Written against **v9** (9.1.2 at authoring, stable since August 2026), every
claim below checked against the current docs at <https://tanstack.com/table>.

**Read the lockfile before writing a line.** v8 (8.21.3) is still the version in
most deployed code, and the two majors are not source-compatible. Guessing wrong
in one direction is loud — `useTable` is not exported from v8, so the import
fails. Guessing wrong in the other direction is the dangerous one: v9 accepts
unknown column and table options **without erroring**, so a v8 habit like
`sortingFn` on a v9 column definition just never sorts the way you asked.

## The one structural change

v9 makes every capability explicit. A table declares its features up front, and
only the registered ones exist — that is what makes the library tree-shakeable,
and it is why a v8 snippet pasted into a v9 table does nothing.

```tsx
import {
    tableFeatures,
    useTable,
    rowSortingFeature,
    createSortedRowModel,
    sortFns,
} from '@tanstack/react-table'

const features = tableFeatures({
    rowSortingFeature,
    sortedRowModel: createSortedRowModel(), // the row model slot for that feature
    sortFns,
})

const table = useTable({ features, columns, data })
```

Three things follow from that shape:

- **A feature without its row model slot gives you the state and the APIs but no
  client-side processing.** Register `rowSortingFeature` and forget
  `sortedRowModel`, and `getToggleSortingHandler()` still works, the sorting
  state still updates, and the rows never reorder. Nothing errors. This is the
  single most common way a v9 table looks broken.
- **The core row model is automatic.** There is no `createCoreRowModel()` to
  register — the v8 ritual of `getCoreRowModel: getCoreRowModel()` has no v9
  counterpart.
- **A row model slot must be listed after its feature in the same
  `tableFeatures()` call**, or the slot fails to type-check.

`createColumnHelper` now takes the features as its first type argument:
`createColumnHelper<typeof features, Person>()`. A helper typed the v8 way
won't know which column options are legal.

## Renames that fail quietly

Each of these is a v8 name that v9 neither accepts nor complains about. Full
list in the reference below; these are the ones that produce a working-looking
table doing the wrong thing.

| v8 | v9 | What you see when you use the v8 name |
|---|---|---|
| `sortingFn` (column) | `sortFn` | Falls back to the inferred default sort |
| `SortingFn` / `sortingFns` | `SortFn` / `sortFns` | Custom sort never registers |
| `columnPinning.left` / `.right` | `.start` / `.end` | Nothing pins |
| `column.pin('left')` | `column.pin('start')` | Nothing pins |
| `enablePinning` | `enableColumnPinning` / `enableRowPinning` | Pinning stays on |
| `columnSizingInfo` state | `columnResizing` | Resize state never reads back |

Two more worth knowing because they change behaviour rather than names:

- **`table.getIsSomeRowsSelected()` changed meaning.** In v8 it was true only
  when *some but not all* rows were selected; in v9 it is true when *at least
  one* is. A header checkbox wired to it as an indeterminate flag now shows
  indeterminate on a fully-selected table.
- **`onStateChange` is gone** from `useTable`. Use the individual
  `on[State]Change` handlers, or `table.store.subscribe(...)`.

## Reading state

v9 backs state with TanStack Store and gives `useTable` an optional second
argument, a selector.

```tsx
const table = useTable(
    { features, columns, data },
    (state) => ({ pagination: state.pagination }),
)
```

**Omitting the selector is safe.** It defaults to `state => state`, so the
component subscribes to every registered slice and re-renders like v8 did. Narrow
it only when you have a re-render problem — and note this default is the opposite
of the sibling library's (`tanstack-pacer` hooks subscribe to *nothing* by
default), so don't carry an instinct across from one to the other.

`table.getState()` is replaced by `table.state`. For a current value with no
subscription, read the atom directly: `table.atoms.pagination.get()`. For a
subscription scoped to one part of the tree, wrap it in `table.Subscribe`.

**Instance methods must be called on their instance.** Destructuring
`const { getValue } = row` loses `this` and throws at call time. v8 tolerated it
in places; v9 does not.

## Standing rules

Not version-specific; these hold on v8 and v9 alike.

- **`data` and `columns` need stable references.** A fresh array literal each
  render invalidates the core row model, so every row and cell object is rebuilt
  from scratch — and with pagination registered, `autoResetPageIndex` fires on
  each rebuild and can loop forever. `useMemo` them, or hold them in state.
  Column definitions declared inline in JSX are the usual culprit.
- **Render through `flexRender`,** or v9's `<table.FlexRender />` component. A
  `header` or `cell` may be a string, a function, or a component; calling it
  directly handles only one of those.
- **Render `table.getRowModel().rows`,** never the core row model. The core rows
  are the pre-processing input — read them and your filters and sorting are
  applied to nothing the user can see.
- **Server-side means `manual*` plus omitting the row model.** Set
  `manualPagination` / `manualSorting` / `manualFiltering` and leave the
  matching slot unregistered. Registering it anyway paginates the already-paginated
  page, so page 2 of 50 renders 10 rows and then nothing.
- **With `manualPagination`, supply `rowCount`,** and the table derives
  `pageCount` from it and the page size. Supplying `pageCount` directly still
  works but leaves `getRowCount()` wrong.
- **Give `getRowId` a stable id** when the data has one. Row selection and
  expansion state are keyed by row id, and the default is the row index — so a
  sort or a filter silently reassigns every selection to different records.
- **`enableColumnFilter` is the column option; `enableColumnFilters` is the
  table option.** There is no `enableFiltering` at either level, and an unknown
  option is ignored rather than rejected.

## Virtualisation

Table has no built-in windowing — pair it with `@tanstack/react-virtual` over
`table.getRowModel().rows` and index back into that array from each virtual item.
Two things break it in practice: the scroll container must be the element
`getScrollElement` returns and must have a real height with `overflow: auto`, and
absolutely-positioned rows need a parent establishing the containing block.
`<tbody>` is a poor one — `display: table-row-group` with positioned children
behaves inconsistently across browsers, which is why most virtualised examples
drop the native table elements for divs.

## Two things this skill does not decide

- **Markup, styling, and which component kit wraps it.** Table is headless by
  design; the project's UI conventions own that.
- **Where the table state lives.** URL, route search params, a store, or local
  `useState` are all valid and the project has a convention.

Migrating a table, or reading v8 code? The complete rename and API-shape list:

[`references/v8-to-v9.md`](references/v8-to-v9.md)
