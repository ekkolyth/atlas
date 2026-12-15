# TanStack Form — wider surface

The parts a form task reaches for occasionally. v1 throughout. The traps that
bite on every form are in `SKILL.md`; this file is the long tail.

## Field meta

`field.state.meta` — five flags that are easy to swap by accident:

| Flag | True when |
|---|---|
| `isTouched` | the user has **changed or blurred** the field |
| `isBlurred` | the field has lost focus at least once |
| `isDirty` | the value has been changed, **even if changed back** |
| `isPristine` | the value has never been changed — the inverse of `isDirty` |
| `isDefaultValue` | the current value equals the default, whatever the history |

`isDirty` and `isDefaultValue` are not opposites: type a character and delete it
and the field is both dirty and back at its default. For "is there anything to
save", that's `isDefaultValue`, not `isPristine`.

Also on meta: `errors`, `errorMap` (keyed by cause), `isValidating`, `isValid`.

## The validator matrix

Per field, and per form on `useForm`:

| Key | Runs |
|---|---|
| `onMount` | once, when the field mounts |
| `onChange` / `onChangeAsync` | every value change |
| `onBlur` / `onBlurAsync` | on blur |
| `onSubmit` / `onSubmitAsync` | on submit |
| `onDynamic` / `onDynamicAsync` | whenever the active `validationLogic` says |
| `onServer` | populated from a server response, cleared on the next run |

Under the default logic a **submit** runs the change, blur, and submit
validators together — a field is never submitted with only its untried
validators.

Debouncing: `asyncDebounceMs` on the field sets a default for every async
validator; `onChangeAsyncDebounceMs` / `onBlurAsyncDebounceMs` override per
cause. Sync validators are not debounced and should not be — they are cheap and
a debounced sync validator just makes errors arrive late.

`onChangeListenTo: ['otherField']` re-runs this field's validators when the
named field changes. `onBlurListenTo` is the blur equivalent.

## Array fields

`mode='array'` on the array field itself — not on the sub-fields:

```tsx
<form.Field name='people' mode='array'>
    {(field) => (
        <>
            {field.state.value.map((_, i) => (
                <form.Field key={i} name={`people[${i}].name`}>
                    {(sub) => (
                        <input
                            value={sub.state.value}
                            onChange={(e) => sub.handleChange(e.target.value)}
                            onBlur={sub.handleBlur}
                        />
                    )}
                </form.Field>
            ))}
            <button type='button' onClick={() => field.pushValue({ name: '' })}>
                Add
            </button>
        </>
    )}
</form.Field>
```

Methods: `pushValue`, `insertValue(i, v)`, `replaceValue(i, v)`,
`removeValue(i)`, `swapValues(a, b)`, `moveValue(from, to)`, `clearValues`.

Keying rows by array index is fine while rows are only appended, and wrong the
moment one is removed or moved — React reuses the DOM node and the field state
follows the index rather than the row. Carry a stable id on each item and key on
that.

## Listeners — side effects, not validation

`listeners` runs on the same causes as `validators` (`onChange`, `onBlur`,
`onMount`, `onSubmit`) but its return value is ignored. This is where "clear the
city when the country changes" belongs:

```tsx
<form.Field
    name='country'
    listeners={{
        onChange: () => {
            form.setFieldValue('state', '')
            form.setFieldValue('postalCode', '')
        },
    }}
/>
```

Doing that inside a validator instead works by accident and re-runs on every
keystroke.

## Reading state without re-rendering everything

```tsx
<form.Subscribe selector={(s) => ({ canSubmit: s.canSubmit, isSubmitting: s.isSubmitting })}>
    {({ canSubmit, isSubmitting }) => (
        <button type='submit' disabled={!canSubmit}>
            {isSubmitting ? 'Saving…' : 'Save'}
        </button>
    )}
</form.Subscribe>
```

`form.useStore(selector)` is the hook form. Form state worth selecting:
`values`, `errors`, `isValid`, `isDirty`, `isPristine`, `isSubmitting`,
`isSubmitted`, `isSubmitSuccessful`, `submissionAttempts`, and `canSubmit`
(`isValid && !isSubmitting`).

## Shared and composed forms

`formOptions({ defaultValues })` factors config out so two components can build
the same form shape:

```ts
const opts = formOptions({ defaultValues: { firstName: '', lastName: '' } })
const form = useForm({ ...opts, onSubmit: async ({ value }) => save(value) })
```

For a project-wide field kit, `createFormHookContexts()` + `createFormHook()`
return a bound `useAppForm`, pre-wired `AppField` / `AppForm` components, and
`withForm` / `withFieldGroup` for splitting one form across components without
losing the value type. That is the supported way to build the field block the
`frontend/form-validation` rule asks for.

## Seeding an edit form

The form captures `defaultValues` once. Passing a live prop does not update the
form when the prop changes — reset when the data arrives or the dialog opens:

```tsx
useEffect(() => {
    if (open) form.reset({ values: existing ?? { name: '' } })
}, [open, existing, form])
```

Reset in the dialog's close handler rather than in `onSubmit`. If submitting
closes the dialog, the close handler runs anyway, so one reset path covers both
outcomes and neither races the other.

## Server errors

A validation failure the server discovers lands under the `onServer` cause and
is cleared on the next run of that field's validators — so a server error
behaves like any other error in `field.state.meta.errors` and disappears when
the user edits the offending field. Write into it with the form's
`setErrorMap` / a field's `setErrorMap` from whatever the submit call returns.

## FormApi essentials

```ts
form.handleSubmit()
form.reset(opts)
form.getFieldValue(name)
form.setFieldValue(name, value)
form.getFieldMeta(name)
form.setFieldMeta(name, updater)
form.validateField(name, cause)
form.validateAllFields(cause)
form.deleteField(name)
```

`setFieldValue` marks the field touched and dirty and triggers change
validation. Pass `{ dontUpdateMeta: true }` when seeding a value
programmatically — otherwise a prefill reads as user input, and every gate keyed
on touched or dirty opens for a field the user has never seen.
