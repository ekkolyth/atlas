---
description: "Hook design — noun-shaped remote control."
applyTo: "**/use-*.ts,**/use-*.tsx"
ecosystem: react
---


# Hook Design

## The mental model: remote control, not toolbox

A toolbox is organized by tool type — all the hammers here, all the screwdrivers there. You have to know what's in it before you can use it. That's what most hooks look like: `createQuestMutation`, `updateQuestMutation`, `deleteQuestMutation` — a pile of labeled tools.

A remote control is organized by **what you're controlling**. You point it at the TV and every button does something to *that thing*. You don't think about the mechanics — you just press play.

Hooks work the same way. `useQuest()` hands you a remote for quests. Every method on it is just a button — `quest.create()`, `quest.complete()`, `quest.remove()`. You never have to say *what* you're acting on, because the remote already knows.

**The test:** can you read it out loud and have it sound like English?

- `quest.complete(id)` → "complete this quest" ✓
- `useCompleteQuestMutation().mutate(id)` → nobody says this ✗

**The other half:** don't make the caller clean up your mess. If something goes wrong inside the hook, the hook handles it — toast, log, done. The caller just calls `quest.create()` and moves on. That complexity lives inside the remote, not in every room that has a TV.


Hooks return a **noun-shaped object** — the hook IS the noun.

```typescript
const quest = useQuest()
quest.create(title, type)
quest.complete(id)
quest.remove(id)

const budget = useBudget()
budget.create(name, amount)
budget.spend(id, amount, note)
budget.data            // the budgets
budget.isPending       // state
```

## Naming

- **Verbs are short and generic** — `create`, `update`, `remove`, `complete`, `spend`, `request`
- **Never suffix with the noun or implementation** — `create` not `createQuest`, `remove` not `removeMutation`, `list` not `bookmarksList`
- **`remove` not `delete`** — consistent across all hooks
- **Data keys match the domain noun** — `budget.budgets`, `notes.notes`, not `budget.budgetData`. Hooks backed by TanStack Query return `{ data }` instead — see Return shape below.

```typescript
// ✅
quest.create()
quest.remove()
budget.budgets
notes.notes

// ❌
quest.createQuest()
quest.deleteMutation()
budget.budgetList
notes.notesData
```

## Structure

- **Data and actions live together** — one hook returns both
- **Loading state always exposed** — on any hook that fetches, `isPending` from TanStack Query, `isLoading` without it
- **Options bag for callbacks** — accept an optional `options` param for `onCreateSuccess`, `onUpdateSuccess`, etc.
- **Errors handled internally** — toast inside the hook, public methods never throw to callers

```typescript
interface UseQuestOptions {
    onCreateSuccess?: () => void
}

const createQuest = (api: Api, input: CreateQuestInput) =>
    api.post('/api/quests', input, questSchema)

export function useQuest(options?: UseQuestOptions) {
    const api = useApi()
    const createMutation = useMutation({
        mutationFn: (input: CreateQuestInput) => createQuest(api, input),
        onSuccess: () => options?.onCreateSuccess?.(),
        onError: (error) => surfaceError(error, { source: 'use-quest/create' }),
    })

    return { create: createMutation.mutate, update, remove, complete }
}
```

## Thin hook boundary

A hook wires React dependencies. It does not contain request implementations or
multi-step domain orchestration.

Keep these at module scope:

- API operations and request construction
- action predicates
- branching or sequencing between operations
- transformations that do not require React state
- workflows that can be expressed through injected dependencies

The hook should:

1. acquire hooks and context dependencies
2. run `useQuery` / `useMutation`
3. bind those dependencies to module-level operations
4. return the domain-facing object

```typescript
const createQuest = (api: Api, input: CreateQuestInput) =>
    api.post('/api/quests', input, questSchema)

const saveQuest = async (api: Api, input: SaveQuestInput) => {
    // domain orchestration
}

function useQuest() {
    const api = useApi()

    return {
        create: (input: CreateQuestInput) => createQuest(api, input),
        save: (input: SaveQuestInput) => saveQuest(api, input),
    }
}
```

Do not define request functions, action dispatch, or multi-step workflows inside
the hook merely because they close over `api`. Pass the dependency explicitly.
A function stays inside the hook only when it genuinely depends on hook-local
reactive state, a mutation object, a query client, or a callback option.

When creating a hook or adding a new operation or dispatch branch to one, review
the hook body for non-reactive work that belongs at module scope. Nested request
or orchestration functions are a standards violation, not an optional refactor.

## Return shape

Return a **plain object** — no classes, no arrays. Keep internal mutation objects (`createMutation`, etc.) out of the return value; expose only the clean action functions.

```typescript
// ✅ clean surface
return {
    data,
    isPending,
    create,
    update,
    remove,
    spend,
    getStats,
}

// ❌ leaking internals
return {
    data,
    createBudgetMutation,
    updateBudgetMutation,
    handleCreate,
}
```

A hook that wraps `useQuery` / `useMutation` returns the query result's
`{ data }` — not a domain-noun key like `budget.budgets`. This keys off TanStack
Query, not the framework: hooks under Start, Next.js, and Expo/mobile all return
`{ data }` alike, so `data`, `isPending`, `error`, and `refetch` read the same on
every query hook in the repo.

Domain-noun keys (`note.notes`, `bill.bills`) are for hooks that own their data
without TanStack Query underneath.

## Composition

Hooks can call other hooks. A domain hook can embed a sub-hook in its return when the relationship is tight:

```typescript
// author.useBook(authorId, authorName) — scoped book actions for that author
const author = useAuthor()
const book = author.useBook(authorId, authorName)
book.request(bookId, bookTitle)
```

Prefer composing at the hook level over composing in components.

## Hook owns data + dispatch, page owns UI state

A hook is the **data surface** for its domain. The page owns ephemeral UI state (dialog open/closed, currently-editing item, search input).

### Hook owns

- Queries + mutations
- Toast/error handling around mutations
- Dispatch logic that routes between mutations (e.g. "if editing, update; else create" → ONE `save()` method)
- `onSaveSuccess` / `onCreateSuccess` callbacks for parent to react

### Page owns

- Dialog open/closed state
- Which item is being edited
- Search/filter inputs
- Local `useState` for UI-only concerns

### The smell

If a page has `handleSave` that branches into `edit(...)` vs `create(...)`, the hook is missing a `save(editingNote, data)` method. Pull the dispatch up.

If a page has `handleEdit` that's just `setEditingNote + setDialogOpen`, that's UI plumbing — keep it in the page (rename to `openEdit` if you like).

### Example

```tsx
import { surfaceError } from '<the project's error reporter>'

// hook
export function useNotes(options?: { onSaveSuccess?: () => void }) {
    const { data, isPending } = useQuery(notesQuery)

    const save = async (editingNote: Note | null, data: NoteSaveData) => {
        try {
            if (editingNote) {
                await updateMutation.mutateAsync({ id: editingNote._id, ...editFields(data) })
            } else {
                await createMutation.mutateAsync(data)
            }
            options?.onSaveSuccess?.()
        } catch (error) {
            surfaceError(error, { source: 'use-notes/save' })
        }
    }
    return { data, isPending, save, remove, update, ... }
}

// page
const [editingNote, setEditingNote] = useState<Note | null>(null)
const { data: notes, save, remove } = useNotes({ onSaveSuccess: closeDialog })

<Dialog onSave={(data) => save(editingNote, data)} />
```
