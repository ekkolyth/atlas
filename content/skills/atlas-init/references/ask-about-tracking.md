# Ask about tracking

"Git-track this atlas? (yes/no, default yes)." Either way, print the lines for the user to add themselves, never edit `.gitignore` directly.

Yes → only the secrets stay out:

```gitignore
.atlas/credentials/
```

That line is not optional. Nothing else ignores `.atlas/`, so without it the
next commit ships every token in `creds.json`.

No → the whole atlas stays out:

```gitignore
.atlas/
```

Tell the user to verify with `git check-ignore -q` against a real *file* path,
never a directory. Exit 0 means ignored. `.atlas/credentials/creds.json` must
exit 0 either way. On a tracked atlas, `.atlas/context/<kind>/<entry>.md` must
exit 1.
