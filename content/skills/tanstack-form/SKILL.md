---
name: tanstack-form
description: "[atlas] use when writing or reviewing a @tanstack/react-form form — useForm, form.Field, validators, error display"
ecosystem: react
---

# TanStack Form

Written against **v1** (1.33.0 at authoring), every claim below checked against
<https://tanstack.com/form/latest> and the installed `@tanstack/form-core`.
Confirm anything version-sensitive against the lockfile before relying on it.

**When** validation should run and **when** errors should appear is not this
skill's call — that's the `frontend/form-validation` rule, and it holds under
any form library. This skill is how you get that behaviour out of this one,
plus the three traps that make an apparently correct implementation of it fail.

## The traps

Ordered by how silently each one fails.

### `isTouched` is true before your `onChange` validator runs

The flag reads like "the user has finished with this field". It is not. In v1
it means *changed **or** blurred*, and `setFieldValue` sets it **before**
dispatching the change validator:

```ts
// form-core, setFieldValue
setFieldMeta(field, (prev) => ({ ...prev, isTouched: true, isDirty: true, … }))
// …then…
this.validateField(field, 'change')
```

So the obvious gate is dead on arrival:

```ts
onChange: ({ value, fieldApi }) => {
    if (!fieldApi.state.meta.isTouched) return // ❌ already true, never returns
    return messageFor(value)
}
```

It reads as "don't nag until they've engaged", compiles, passes review, and
shows an error on the first keystroke of an untouched field — the exact
behaviour it was written to prevent. Use **`isBlurred`**, which means only what
it says.

### A schema validator and a function validator hand back different shapes

Pass a function and `field.state.meta.errors` holds whatever you returned,
usually a string. Pass a Standard Schema (Zod, Valibot, ArkType, Effect) and the
field's errors are `StandardSchemaV1Issue[]` — **objects**, flattened into the
same array:

```tsx
{field.state.meta.errors[0]}          // ❌ "Objects are not valid as a React child"
{field.state.meta.errors[0]?.message} // ✅ with a schema validator
```

A form that mixes both sources ends up with both shapes in one array and a
render that works until someone adds a schema to the wrong field. Pick one
shape and normalise at the boundary — a helper that runs the schema and returns
the first issue's message keeps everything a string.

### Only `undefined` means valid

Errors are collected as every `errorMap` entry that is not `undefined`. `null`,
`false`, and `''` are all kept, so a validator ending `return null` marks the
field permanently invalid with an error that renders as nothing — an
un-submittable form with no visible reason.

## Wiring the blur-then-live pattern

Two validators, one gate. The change validator is the one that gets suppressed;
the blur validator always runs.

```ts
const messageFor = (schema: z.ZodTypeAny, value: unknown) =>
    schema.safeParse(value).error?.issues[0]?.message

export const revalidateAfterBlur = (schema: z.ZodTypeAny) => ({
    onBlur: ({ value }) => messageFor(schema, value),
    onChange: ({ value, fieldApi }) =>
        fieldApi.state.meta.isBlurred
            ? messageFor(schema, value)
            : undefined,
})
```

```tsx
<form.Field name='name' validators={revalidateAfterBlur(nameSchema)}>
    {(field) => {
        const hasError =
            field.state.meta.isBlurred &&
            field.state.meta.errors.length > 0
        return (
            <div>
                <input
                    value={field.state.value}
                    onChange={(e) => field.handleChange(e.target.value)}
                    onBlur={field.handleBlur}
                    aria-invalid={hasError}
                />
                {hasError && <p>{field.state.meta.errors[0]}</p>}
            </div>
        )
    }}
</form.Field>
```

Never ship `onChange` alone (errors while typing on a fresh field) or `onBlur`
alone (the user sees the error, fixes it, and it stays on screen). The pair is
the unit.

Two details make the pair safe:

- **`onBlur={field.handleBlur}` is load-bearing.** Without it there is no blur
  event, so no blur validation, no `isBlurred`, and the change validator's gate
  never opens. The single most common reason "validation doesn't work".
- **Submit runs the change, blur, and submit validators together.** A field the
  user never blurred is still caught on submit by the ungated `onBlur`
  validator, so gating the change half loses nothing.

`asyncDebounceMs` on the field (or `onChangeAsyncDebounceMs` per cause) covers
the async half — `onChangeAsync` / `onBlurAsync` take the same gate, and
`field.state.meta.isValidating` drives the spinner.

### `revalidateLogic()` — the built-in alternative

v1 ships a pluggable strategy that does a related job without a hand-rolled
gate. Pass it as `validationLogic` on `useForm` and write the rule once as an
`onDynamic` validator:

```ts
useForm({
    validationLogic: revalidateLogic({ mode: 'blur', modeAfterSubmission: 'change' }),
    …
})
```

Know what it actually keys on before choosing it: the switch from `mode` to
`modeAfterSubmission` is **form-scoped**, driven by `submissionAttempts`, not by
whether *this* field has been blurred. So it gives "validate on blur until the
first submit attempt, then live everywhere" — good for a short form submitted as
a unit, not the same thing as per-field live correction. Where the distinction
matters, keep the paired validators above.

## Cross-field rules

Two routes, and the choice is about where the error should land:

- **A form-level validator** (`validators` on `useForm`) sees the whole value
  object. The error attaches to the form.
- **`onChangeListenTo: ['password']`** on the dependent field re-runs *that
  field's* validator when the named field changes, so the error attaches to the
  field the user has to fix. Usually what you want.

Read the other field with `fieldApi.form.getFieldValue('password')`.

## Edit mode: seed with `reset`, not with live defaults

`useForm` hands its options back to the core on every render, but `update()`
adopts a changed `defaultValues` **only while the form is untouched** — and
form-level `isTouched` is true as soon as any field's is, so from the first
keystroke:

```ts
// form-core, FormApi.update
const shouldUpdateValues =
    options.defaultValues &&
    !evaluate(options.defaultValues, oldOptions.defaultValues) &&
    !this.state.isTouched
```

So piping the record straight into `defaultValues` works right up until someone
types, then silently stops: reopen the dialog on a different record and it still
shows the previous one's edits. Seed explicitly instead, keyed on the open flag
and the record:

```tsx
useEffect(() => {
    if (open) form.reset(existing ?? { name: '' })
}, [open, existing, form])
```

`reset` takes the values **positionally** — `reset({ values })` makes `values` a
field — and it clears every field's meta, so `isBlurred` goes back to false and
the error gate closes with it.

### Reset on close, not in `onSubmit`

Put the reset in the dialog's close handler. If `onSubmit` closes the dialog the
close handler runs anyway, so resetting there is one path instead of two — and
it covers the cancel that `onSubmit` never sees.

```tsx
<Dialog
    open={open}
    onOpenChange={(next) => {
        if (!next) form.reset()
        onOpenChange(next)
    }}
>
```

## Adapters are gone

`validatorAdapter`, `zodValidator()`, and `@tanstack/zod-form-adapter` are v0
API. v1 speaks Standard Schema natively — pass the schema straight in:

```ts
validators: { onBlur: userSchema } // ✅ v1
```

Most tutorials, and most pretrained answers, still show the adapter. It is not
merely unnecessary; the package is unmaintained and the option no longer exists.

## Render cost

Every keystroke updates the store. Subscribe with a selector, never to the whole
state:

```tsx
<form.Subscribe selector={(s) => s.canSubmit}>
    {(canSubmit) => <button type='submit' disabled={!canSubmit}>Save</button>}
</form.Subscribe>
```

`form.useStore((s) => s.isValid)` is the hook form of the same thing. Reading
`form.state.values` in the component body re-renders the whole form on every
character.

And `e.preventDefault()` in the submit handler before `form.handleSubmit()`, or
the page reloads.

## Two things this skill does not decide

- **Which schema library, and where schemas live.** Any Standard Schema library
  works; file layout and naming are the project's call — read its local rules.
- **Whether call sites see this API at all.** Most projects wrap label, control,
  error, and gate in one field block so call sites pass a schema and nothing
  else. Where one exists, use it rather than hand-rolling `form.Field`.

Field meta reference, array fields, listeners, `formOptions`, server-side
validation, and the full validator matrix:

[`references/api.md`](references/api.md)
