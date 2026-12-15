# v8 → v9

The full change list, for migrating a table or reading v8 code with v9 in your
head. Checked against the React migration guide at
<https://tanstack.com/table/latest/docs/framework/react/guide/migrating>.

Adapter functions differ per framework — React `useTable`, Angular
`injectTable`, Solid/Svelte/Alpine `createTable`, vanilla `constructTable` — but
every one takes the same core options, so everything below is framework-neutral
unless it names React.

## Creating the table

```tsx
// v8
import { useReactTable, getCoreRowModel, getSortedRowModel, sortingFns }
    from '@tanstack/react-table'

const table = useReactTable({
    columns,
    data,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
    sortingFns,
})
```

```tsx
// v9
import { useTable, tableFeatures, rowSortingFeature, createSortedRowModel, sortFns }
    from '@tanstack/react-table'

const features = tableFeatures({
    rowSortingFeature,
    sortedRowModel: createSortedRowModel(),
    sortFns,
})

const table = useTable({ features, columns, data })
```

## Row models

Registered as slots inside `tableFeatures()`, each after the feature it belongs
to. The core row model is implicit — nothing to register.

| v8 option | v9 slot | v9 factory |
|---|---|---|
| `getCoreRowModel()` | — | automatic |
| `getFilteredRowModel()` | `filteredRowModel` | `createFilteredRowModel()` |
| `getSortedRowModel()` | `sortedRowModel` | `createSortedRowModel()` |
| `getPaginationRowModel()` | `paginatedRowModel` | `createPaginatedRowModel()` |
| `getExpandedRowModel()` | `expandedRowModel` | `createExpandedRowModel()` |
| `getGroupedRowModel()` | `groupedRowModel` | `createGroupedRowModel()` |

## Stock features

Pass to `tableFeatures()` alongside any row model slot the feature needs:

`cellSelectionFeature`, `cellSpanningFeature`, `columnFacetingFeature`,
`columnFilteringFeature`, `columnGroupingFeature`, `columnOrderingFeature`,
`columnPinningFeature`, `columnResizingFeature`, `columnSizingFeature`,
`columnVisibilityFeature`, `globalFilteringFeature`, `rowAggregationFeature`,
`rowExpandingFeature`, `rowPaginationFeature`, `rowPinningFeature`,
`rowSelectionFeature`, `rowSortingFeature`.

Only what you register is bundled. That is the point of the redesign — a table
using two features no longer ships the code for seventeen.

## Renames

| v8 | v9 |
|---|---|
| `useReactTable` | `useTable` |
| `sortingFn` (column option) | `sortFn` |
| `column.getSortingFn()` | `column.getSortFn()` |
| `SortingFn` (type) | `SortFn` |
| `sortingFns` (registry) | `sortFns` |
| `columnPinning.left` / `.right` | `columnPinning.start` / `.end` |
| `column.pin('left')` | `column.pin('start')` |
| `column.getIsPinned() === 'left'` | `=== 'start'` |
| `table.getLeftHeaderGroups()` | `table.getStartHeaderGroups()` |
| `table.getRightHeaderGroups()` | `table.getEndHeaderGroups()` |
| `enablePinning` | `enableColumnPinning` / `enableRowPinning` |
| `columnSizingInfo` (state) | `columnResizing` |
| `setColumnSizingInfo()` | `setColumnResizing()` |
| `onColumnSizingInfoChange` | `onColumnResizingChange` |
| `table.getState()` | `table.state` |

Sizing and resizing split into two features in v9: `columnSizingFeature` owns
the widths, `columnResizingFeature` owns the drag interaction.

The `filterFns` / `sortFns` / `aggregationFns` registry exports are deprecated
in favour of importing the individual `filterFn_*`, `sortFn_*`, and
`aggregationFn_*` functions and registering only the ones used.

## State

```tsx
// v8
const state = table.getState()

// v9 — reactive, via the useTable selector
const table = useTable({ features, columns, data }, (s) => ({ sorting: s.sorting }))
const { sorting } = table.state

// v9 — a current value with no subscription
const sorting = table.atoms.sorting.get()

// v9 — a subscription scoped to one part of the tree
<table.Subscribe selector={(s) => ({ columnFilters: s.columnFilters })}>
    {() => <tbody>…</tbody>}
</table.Subscribe>
```

`onStateChange` is not part of the v9 model. Use the per-slice
`on[State]Change` options, or subscribe to the store:

```tsx
const unsubscribe = table.store.subscribe((state) => { /* … */ })
```

Controlled state the v8 way — `state: { sorting }` plus `onSortingChange` —
still works. The v9-native alternative hands the table an external atom, and
then the matching `on[State]Change` is unnecessary:

```tsx
const paginationAtom = useCreateAtom({ pageIndex: 0, pageSize: 10 })
const table = useTable({ features, columns, data, atoms: { pagination: paginationAtom } })
```

## Rendering

`flexRender` is unchanged and still exported. v9 adds a component form:

```tsx
<table.FlexRender header={header} />
<table.FlexRender cell={cell} />
```

## Column helper and meta

```tsx
// v8
const columnHelper = createColumnHelper<Person>()

// v9 — features first
const columnHelper = createColumnHelper<typeof features, Person>()
```

Declaration merging still works, with an extra type parameter:

```tsx
declare module '@tanstack/react-table' {
    interface ColumnMeta<TFeatures, TData, TValue> {
        align?: 'left' | 'center' | 'right'
    }
}
```

v9 also offers per-table meta typing with no module augmentation at all, which
avoids one global shape shared by every table in the app:

```tsx
const features = tableFeatures({
    columnMeta: metaHelper<{ align?: 'left' | 'center' | 'right' }>(),
})
```

## Behaviour changes

- `table.getIsSomeRowsSelected()` now means *at least one row selected*. In v8
  it meant *some but not all*.
- Instance methods must be called on their instance. `const { getValue } = row`
  loses `this` and throws.

## The temporary bridge

`useLegacyTable` accepts v8 options and lets a large table move in stages:

```tsx
import { useLegacyTable, getCoreRowModel, getSortedRowModel }
    from '@tanstack/react-table/legacy'
```

It is deprecated on arrival and includes every feature by default, so it forfeits
the tree-shaking that is most of the reason to be on v9. Treat it as scaffolding
with a removal date, not a destination.
