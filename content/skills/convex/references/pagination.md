# Pagination

```ts
import { v } from "convex/values";
import { query } from "./_generated/server";
import { paginationOptsValidator } from "convex/server";

export const listWithExtraArg = query({
    args: { paginationOpts: paginationOptsValidator, author: v.string() },
    handler: async (ctx, args) => {
        return await ctx.db
          .query("messages")
          .filter((q) => q.eq(q.field("author"), args.author))
          .order("desc")
          .paginate(args.paginationOpts);
    },
});
```

`.paginate()` returns `{ page, isDone, continueCursor }`.
