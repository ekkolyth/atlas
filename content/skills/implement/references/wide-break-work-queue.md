# Wide-break work queue

When a change breaks the build in bulk, capture the complete list once, group it
by module, order those groups by dependency, and assign one owner per group.
Re-run the build after each independent wave, rather than after each error. A
large error count is a grouping problem until evidence shows otherwise.

This is shared by standalone implementation and repair. Delegated repair follows
its parent’s bounded assignment instead of creating a work queue.
