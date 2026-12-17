---
name: merge-config
description: "[atlas] use when merging a tool's config from several machines into one agreed file, then backing it up and syncing it"
argument-hint: "<tool> — whose config to merge, e.g. claude, codex, zed"
---

Merge one tool's config from every machine the user runs it on, plus the backup copy kept in a repo, into one agreed **shared file**. Then write the shared file to this machine and to the backup. The user decides every key. You bring a complete diff, the documented meaning of each key, and one question per difference.

## Steps

### 1. Find the sources

- **Live file:** the tool's config on this machine. Read the whole file.
- **Backup:** the repo copy. Look for its path in the atlas `context/reference/` entries first. If there is no entry, run `git ls-files | grep -i <tool>`, confirm the match with the user, and offer to record the path as a `reference` entry with `atlas-update`. Read every backup file for the tool, and run `git log` on each to see when it last changed.
- **Apply path:** whatever copies the backup onto a machine. If nothing does, tell the user that syncing is a manual copy.
- **Other machines:** ask the user to paste each machine's file (`cat <path>`), with every token, API key, and password replaced by `<redacted:LAST4>`, where `LAST4` is the value's last four characters. The last four characters let you tell two values apart without seeing either one. Never quote a secret value back, and never print one from the live file.
- **Operating system:** record the operating system of this machine (`uname -s`) and ask for the operating system of each other machine.

**Done when** you have read every source in full, every machine has a recorded operating system, and the user confirms no machine is missing.

### 2. Look up each key

Fetch the tool's own settings docs and look up every key that appears in any source. Take each meaning from the docs. Mark a key the docs don't cover as `not stated`. For each key, note its default, its allowed values, the minimum version it needs, and whether it belongs in this file.

**Done when** every key in every source has a meaning from the docs or is marked `not stated`.

### 3. Lay out the diff

Build one table with a row for every key where the sources differ, including keys that only one source has:

| Key | <one column per machine> | Backup | Recommended |
|---|---|---|---|

Show every secret value as `<redacted:LAST4>`, in this table, in the questions in step 4, and in the preview in step 5. Give each recommendation a one-clause reason. Mark the **machine-local** keys: absolute paths, versioned cache paths, commands for tools installed on only one machine, and blocks the tool generated for this host. The recommendation for a machine-local key is usually to leave it out of the shared file. The user can still choose to share it.

Mark the **secret** keys too: tokens, API keys, passwords, and any `env` or header value under an MCP or server entry. A secret key is always machine-local, even when every source agrees on it. It never goes into the shared file or the backup, and the user cannot choose to share it. List the secret keys under the table so the user knows each machine keeps its own.

Mark the **OS-specific** keys: keys whose value differs because the machines run different operating systems, such as path formats, shells, keybindings, fonts, and platform-only settings. Machines on the same operating system usually agree on these.

Under the table, list the keys every source already agrees on. Then list documented settings that no source uses but would help the user. Tie each one to something concrete, like a rule the user keeps or a problem from this session, and make sure it changes behaviour from the default.

**Done when** every key that differs has a row with a recommendation.

### 4. Ask about each row

Ask every question in this step with the harness's question tool, one question per call. If any key is OS-specific, ask first whether to keep one shared file for every machine, or one shared file per operating system. Name the OS-specific keys and each operating system's values in the question. With one file per operating system, ask the user for each file's backup path, and settle each OS-specific key once per operating system. Every later step then applies to each shared file, and each machine uses the file for its own operating system.

Then ask about each row in table order, then ask about the suggested settings. Number the questions per `list-nesting.md`. Make each question complete on its own: name the key, give each source's value, and put the recommended option first.

- If the answer is free text, a question, or a value you didn't offer, respond to it, then ask again under the same number until the key is settled.
- If a key needs a minimum version, say what an older version does with it. Some tools ignore the whole file.
- If the shared file leaves out a key that one machine needs, say that the machine keeps the key, because steps 6 and 7 merge the shared file in rather than copying it over.

**Done when** every row and every suggested setting has an answer.

### 5. Confirm the shared file

Show the complete file as a preview in one final question. Next to it, list every value you interpreted from a free-text answer and every key you dropped. Write files only after the user approves.

**Done when** the user approves the exact file.

### 6. Write it

1. Ask which branch the backup change goes on, unless that is already settled.
2. Write the approved shared file to the backup path. Parse it with the format's own parser, for example `jq -e .` for JSON. Delete any backup files the user chose to delete.
3. Merge the backup into the live file on this machine with the merge command from step 7, so this machine keeps its machine-local and secret keys the same way the other machines do. Parse the live file afterwards. Then delete by hand, from the live file, the keys and array entries the user chose to drop.
4. Before you commit, search the backup diff for secret-shaped values: known token prefixes such as `ghp_`, `github_pat_`, `sk-`, `xox`, and `AKIA`, and long base64 or hex strings. If one appears, stop and remove it. Do not commit.
5. Run the project's linter on the backup, then commit with `/commit`.

**Done when** the commit exists, the backup is the approved shared file and holds no secret value, the live file parses and has the backup's value for every shared key, and the linter exits `0`.

### 7. Give steps for the other machines

For each other machine, give the user:

- **A version check** for every key that needs a minimum version.
- **A merge command**, so the machine-local keys survive. Copy the live file to `<live>.bak` first. For JSON:

  ```sh
  cp <live> <live>.bak && jq -s 'def m($a; $b): if ($a|type) == "object" and ($b|type) == "object" then reduce (($a + $b) | keys_unsorted[]) as $k ($a; .[$k] = m($a[$k]; $b[$k])) elif ($a|type) == "array" and ($b|type) == "array" then $a + ($b - $a) elif $b == null then $a else $b end; m(.[0]; .[1])' <live> <backup> > <tmp> && mv <tmp> <live>
  ```

  Objects merge key by key, and the backup wins every conflict between two plain values. Arrays merge as a union: the live entries stay and the backup's new entries go on the end. So the merge removes nothing. Do not use `jq -s '.[0] * .[1]'`, because it replaces whole arrays. For JSONC, TOML, or YAML, give the equivalent for that format, or a list of manual edits.
- **Leftovers:** keys and array entries the merge keeps that the user chose to drop, to delete by hand.

New settings usually apply only to new sessions. Tell the user which settings you could not check in this session.

**Done when** each machine has its version check, merge command, and list of leftovers.
