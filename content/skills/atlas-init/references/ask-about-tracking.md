# Ask about tracking

"Git-track this atlas? (yes/no, default yes)." Either way, print the lines for the user to add themselves, never edit `.gitignore` directly.

Yes → only the secrets stay out. When git ignores the atlas today, adding a line
can't change that, so find the one that does it:

```sh
git check-ignore -v .atlas/README.md    # prints <file>:<line>:<pattern>
```

Have the user delete that line, which can also sit in `.git/info/exclude` or a
global ignore file, and add this one:

```gitignore
.atlas/credentials/
```

That line is not optional. Nothing else ignores `.atlas/`, so without it the
next commit ships every token in `creds.json`.

No → the atlas stays out, except the sync record `atlas sync` reads on a fresh clone:

```gitignore
.atlas/*
!.atlas/.atlas.config.json
```

If git already tracks a file under `.atlas/credentials/`, an ignore line does
nothing for it. See the credentials check in **Scaffold** in
[SKILL.md](../SKILL.md).

Tell the user to verify with `git check-ignore -q` against a real *file* path,
never a directory. Exit 0 means ignored. The one exception is the folder
`.atlas/credentials`, which must exit 0 either way: the `.gitignore` inside it
already covers its files, so checking a file would hide a missing root line. On a tracked atlas, `.atlas/context/<kind>/<entry>.md` must
exit 1.
