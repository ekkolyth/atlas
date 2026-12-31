---
description: "TypeScript naming conventions."
applyTo: "**/*.ts,**/*.tsx"
ecosystem: typescript
---

# Naming Conventions

## Identifiers

| Kind | Convention | Example |
|---|---|---|
| Component | PascalCase | `BillTable`, `RecipeCard` |
| Hook | camelCase, `use` prefix | `useBill`, `useRecipe` |
| Function | camelCase | `formatTimestamp`, `extractText` |
| Variable / prop | camelCase | `editingNote`, `isLoading` |
| Type / interface | PascalCase | `BillRowEntry`, `Recipe` |
| Constant | camelCase if local, UPPER_SNAKE if module-level config | `BILLING_CYCLE_LABELS` |
| Convex table id | matches table name | `Id<'subscriptionEntries'>` |

## No redundant suffixes / stuttering

- Context files: `context/notification.tsx` not `context/notification-context.tsx`
- Type files: `types/discord.ts` exporting `DiscordUser` not `DiscordUserType`
- Component props live next to the component as `interface BillRowProps`, never `BillRowComponentProps`

## Domain-vs-implementation rename trap

If two unrelated subjects share a name (e.g. coffee `useSubscription` for product subscriptions vs budget `useSubscription` for bills):

- Rename the **less-domain-specific** one to its actual subject
- Backend table renames are separate work (data migration risk) — leave Convex table names alone, rename only the TS surface, and leave a TODO comment on the hook that consumes the old table
