# Canonicalize class lists

`canonicalize` collapses shorthands (`mt-2 mr-2 mb-2 ml-2` → `m-2`), resolves overrides (`py-3 p-1 px-3` → `p-3`), maps arbitrary values to named utilities, and sorts classes. Write `<runner>` as the project's package runner: `bunx` under bun, `npx` under npm.

1. Find the class strings in the requested files.
2. Run `<runner> @tailwindcss/cli canonicalize` on them. Pass `--css path/to/input.css` if the project uses a custom CSS entry file.
3. Apply the changed strings back to the source.
4. Confirm each string still expresses the same visual intent, then run the project's formatter.

A single class string:

```sh
<runner> @tailwindcss/cli canonicalize "mt-2 mr-2 mb-2 ml-2"
# m-2
```

Several class strings as positional arguments, each returned on its own line:

```sh
<runner> @tailwindcss/cli canonicalize "py-3 p-1 px-3" "mt-2 mr-2 mb-2 ml-2"
# p-3
# m-2
```

Class strings piped on stdin, one per line:

```sh
printf 'py-3 p-1 px-3\nmt-2 mr-2 mb-2 ml-2\n' | <runner> @tailwindcss/cli canonicalize
# p-3
# m-2
```

`--format json` or `--format jsonl` gives structured output with `input`, `output`, and `changed` fields:

```sh
<runner> @tailwindcss/cli canonicalize --format json "py-3 p-1 px-3"
# [{ "input": "py-3 p-1 px-3", "output": "p-3", "changed": true }]
```

`--stream` processes stdin line by line without buffering:

```sh
<runner> @tailwindcss/cli canonicalize --stream
```
