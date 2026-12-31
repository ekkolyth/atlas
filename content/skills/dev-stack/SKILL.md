---
name: dev-stack
description: "[atlas] use when setting up a repo so agents can run its app, tests, and databases through guarded dev-stack scripts"
---

# Set Up the Dev Stack

Maps the repo's own scripts for starting, stopping, and checking its app, tests, and databases in `tools/dev-stack.md`, against the [contract](references/contract.md). Then installs a guard that blocks raw dev-server, docker, and migration commands in Claude Code, Codex, and OpenCode, so agents go through the mapped scripts.

## What Gets Blocked

The `BLOCKED` array at the top of [the guard](scripts/dev-stack-guard.sh) is the list.

The repo's mapped commands, run exactly as written, are always allowed.

## Steps

### 1. Check `jq`

Run `command -v jq`. Missing → tell the user to install it and stop.

### 2. Find the repo's scripts

Read the package manifest's `scripts`, `Makefile` targets, and compose files. Ask the user which existing command does each of `up`, `down`, `status`, `reap`. Any may be left unmapped. Also ask which tool runs the stack (`approved`), offering whatever the compose file or Makefile shows.

### 3. Check each mapped command against the contract

Running `/dev-stack` is the user's authorisation for these runs, before the entry exists.

Run every mapped value through `bash -c`, the way the guard runs it, from the repo root.

- Run `up` under a hard limit of 120 seconds (`timeout 120 bash -c '<up>'`; on macOS without coreutils, `perl -e 'alarm 120; exec @ARGV' bash -c '<up>'`) and time it. More than 90 seconds is a gap even when it succeeds.
- Check `up`: exit 0, and every stdout line matches `^[A-Z_][A-Z0-9_]*=`.
- Run `up` a second time and check it returns the same lines (reuse).
- Run `status`: exit 0 with the same lines.
- Run `down`: exit 0.
- Run `status` again: exit 3.
- Run `down` again: exit 0.
- If `reap` is mapped, run it once and check that it exits 0 and that every stdout line is a single token.
- If `up` exits 1, also check the failure shape: stderr line 1 names a service, followed by its log lines. Record any other non-zero exit, such as a timeout, as its own gap with the exit code.

List every miss as a gap with the command and what it did. Don't edit the user's scripts unless they ask.

### 4. Write `.agents/atlas/tools/dev-stack.md`

Use the contract's entry format and follow the `atlas-init` skill's write rules for tools entries (**Write the file** in [tools](../atlas-init/references/tools.md)). The body names which services start, which APIs run in fixture mode, the gaps from step 3, and links the contract.

### 5. Install the guard

Copy [the guard](scripts/dev-stack-guard.sh) to `.agents/hooks/dev-stack-guard.sh` and run `chmod +x` on it.

If an installed copy already exists and its `BLOCKED` array differs from the bundled one, show the user both arrays and ask which to keep before copying. Copy the bundled guard, then write the `BLOCKED` array the user kept into the installed copy.

Then write the entry's hash with `.agents/hooks/dev-stack-guard.sh --hash > .agents/hooks/dev-stack.sha256`.

### 6. Install the adapters

Install one adapter for each harness the repo uses, judged by which of `.claude/`, `.codex/`, `.opencode/` exist; ask when none do.

- **Claude Code**: merge [templates/claude-settings.json](templates/claude-settings.json) into `.claude/settings.json`'s `hooks`, appending to existing event arrays, never replacing them, and skipping any entry whose `command` already appears in that event's array.
- **Codex**: merge [templates/codex-hooks.json](templates/codex-hooks.json) into `.codex/hooks.json` the same way.
- **OpenCode**: copy [templates/opencode-plugin.ts](templates/opencode-plugin.ts) to `.opencode/plugins/dev-stack.ts`. It hooks the `shell` tool through `execute.before`.

### 7. Offer customisation

Ask whether to add or remove blocked patterns. Edit the `BLOCKED` array in the installed copy.

### 8. Verify the guard

Run `echo '{"tool_input":{"command":"bun dev"}}' | .agents/hooks/dev-stack-guard.sh` and expect exit 2.

Run the mapped `up` command through it as an argument and expect exit 0.

### 9. Hand back

Tell the user to trust the Codex hooks in Codex's `/hooks` (Codex skips untrusted hooks). Note that Claude Code shows changed hooks in `/hooks` for review, and that the OpenCode plugin hasn't been tested against a live OpenCode. List the gaps from step 3.

Tell them that editing `tools/dev-stack.md` turns off the session hooks' `reap` and `down` until `/dev-stack` is rerun.

Tell them the guard and adapters live in gitignored config folders, so a worktree only has them if those folders are copied in, as [/implement does](../implement/SKILL.md#working-in-a-worktree).
