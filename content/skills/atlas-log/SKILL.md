---
name: atlas-log
description: "[atlas] use when a skill run needs its working folder under .agents/logs, or the folder naming rules"
---

A **run folder** holds the working files one skill run produces and nobody else publishes: briefs, reports, review packages, ledgers, logs. It lives at `<git-root>/.agents/logs/<skill>/<run>/`.

## Get a run folder

1. Run `../atlas-log/scripts/workspace <skill> <run>`. It creates the folder if it is missing and prints its absolute path. `<skill>` is your own skill name; `<run>` is `YYYY-MM-DD-<slug>` or `YYYY-MM-DD-<TICKET>-<slug>`. Exit 2 means a bad argument and nothing was created. **Done when** the folder exists and its path is in hand.
2. For file and folder naming, read [the logs layout](references/logs.md). **Done when** every file you write is named per that layout.

A skill called by another skill writes into the caller's run folder instead of opening its own; `references/logs.md` covers that.
