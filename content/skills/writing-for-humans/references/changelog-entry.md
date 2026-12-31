# Changelog entry

A changelog entry tells someone upgrading one package what one change means for them. In a repo that uses changesets, the entry is the body of a changeset file.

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

## Length

Aim for one sentence per fix or feature and under 100 words per package. Spend extra words only on required upgrade steps. Replace export lists with one useful example. For long rename lists, show the pattern and exceptions, pointing to a verified migration guide for the full mapping. Skip details about other platforms.

Read each sentence aloud in your head. Cut anything that doesn't help someone understand the change or act on it. Skip implementation details and closing summaries.

When one entry has to cover several changes, put breaking changes first and give each change its own short paragraph. The overview of a whole release belongs in [the release notes](release-notes.md), not in an entry.
