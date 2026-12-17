# Write for the person upgrading

What would you tell a teammate who uses this package? Start there. These examples show tone, not facts to copy.

## Fix

Mechanical: “Corrected falsy value handling in the report rendering pipeline.”

Peer: “Reports now show `0` instead of leaving the field blank.”

Name the symptom and the result. One sentence is often enough.

## Feature

Mechanical: “Added support for country-aware validation via a shared schema factory.”

Peer: “To check UK phone numbers, pass `createPhoneSchema('UK')` to the field. Choosing a country alone only formats the number.”

Show when the feature helps. Include an import path or a default only if the reader needs it.

## Breaking change

Mechanical: “Renamed the report resolver and updated its props to align with the new naming convention.”

Peer: “If you render report fields directly, replace `getFieldComponent(node)` with `<ReportDisplay node={node} />`. Your saved report data stays the same.”

Put the affected reader and the fix first. Mention what stays the same when it saves someone unnecessary work. If several names changed, pair them instead of making readers match two lists:

| Before | After |
| --- | --- |
| `Simple` | `ReportText` |
| `Nested` | `ReportGroup` |
| `MediaGrid` | `ReportMediaGrid` |

For a longer release, put breaking changes first and group the rest under short labels for the features people use. Skip empty sections, implementation details and closing summaries.
