# Components

Extracting an existing page, section, or prototype into reusable components, and organizing UI code.

## Procedure

1. Read the project's existing component patterns before creating anything.
2. Find repeated patterns, logical sections, and self-contained blocks.
3. Extract them, with spacing set at the call site and a configurable `className`.
4. Reuse or extend an existing project component wherever one fits. Buttons and form elements are the usual candidates.
5. Re-scan the extracted components for duplication that is left.

**Done when** a re-scan finds no repeated structure and the extracted UI renders and behaves as before.

## Rules

- Break a design into small, focused components. Don't render everything in one large component.
- Never bake margins into a component. Apply them at the call site. Every component accepts a `className` and merges it into its top-level element's classes. That `className` carries spacing and layout, never an override of a style the component owns (R3 in [ui-checks.md](ui-checks.md)).
- Merge classes with the project's class-merge helper (`cn`, `clsx`, or similar). Use whatever the project already has.
- Extract form controls by HTML element: one `Input` for every `<input>` type, one `Select`, one `Textarea`. Never make type-specific components like `EmailInput` or `PasswordInput`. Check for existing ones first.
- When two or more elements share structure and styling and differ only in props such as label, placeholder, or type, make one component parameterized by those props.
- After extracting, scan for shared patterns that are still duplicated: section container with max-width and padding, heading group (eyebrow, heading, subheading), card shell, button styles. Extract those too.
- Always use existing project components when they exist, rather than creating new ones.

## Check

- Run the project's formatter, linter, typecheck, and tests.
- Confirm the extracted components preserve the original UI and behavior.
