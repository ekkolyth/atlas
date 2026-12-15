# Scheduling guidelines

## Cron guidelines

- Only use `crons.interval` or `crons.cron` — not `crons.hourly`, `crons.daily`, or `crons.weekly`.
- Both methods take a `FunctionReference` — do NOT pass the function directly.
- Define crons by declaring a top-level `crons` object and exporting it as default.
- Always import `internal` from `_generated/api` when a cron calls an internal function, even in the same file.
