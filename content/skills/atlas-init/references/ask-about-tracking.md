# Ask about tracking

"Git-track this atlas? (yes/no, default no)." Yes → print this for the user to add themselves, never edit `.gitignore` directly:

```gitignore
.agents/*
!.agents/atlas/
.agents/atlas/*
!.agents/atlas/context/
!.agents/atlas/vocabulary/
!.agents/atlas/tools/
!.agents/atlas/README.md
!.agents/atlas/vision.md
# ...but never the secrets inside it.
.agents/atlas/credentials/
```

The carve-out has to be stepwise like that, and the last line is not optional.

The obvious two-line form — `!.agents/atlas/` followed by `!.agents/atlas/**` —
silently does nothing: git won't re-include a file whose parent directory is
excluded, so a negation beneath an ignored directory never matches. It fails against an ignored `.agents/` parent, with no warning. And un-ignoring the
atlas re-includes `credentials/` along with it — drop that last line and the
next commit ships every token in `creds.json`.

Tell the user to verify with `git check-ignore -q <path>; echo $?` against a real
*file* path, never a directory. `.agents/atlas/context/<kind>/<entry>.md` should
print 1, meaning not ignored; `.agents/atlas/credentials/creds.json` must print 0.
