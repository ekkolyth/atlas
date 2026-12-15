# File storage guidelines

- `ctx.storage.getUrl()` returns a signed URL (or `null` if the file doesn't exist).
- Do NOT use the deprecated `ctx.storage.getMetadata()` — query the `_storage` system table instead.
- Files are stored as `Blob` objects; convert to/from `Blob` when reading/writing.
