# Ekko Agent Instructions

Use the rule directory for your harness wherever this router says `<rules>`:
- Codex → `.codex/rules/`
- OpenCode → `.opencode/rules/`
- Zed → `.agents/rules/`
Cursor and Copilot: your rules load natively; ignore this file.
Read each listed rule from your own harness directory.

`.agents/rules/local/` is this repository's own layer: rules specific to
this repo, not shipped by the router, and they win over any file listed below
on conflict. Read everything under it at the start of every session.

CRITICAL: rule files are not preloaded. Load one only
when it's relevant to the task at hand — never load the whole directory up
front. Once loaded, treat its contents as mandatory instructions for that
work, not a suggestion.

Skills and sub-agents need no routing. `atlas install` installs them in your
home folder: `~/.agents/skills/`, `~/.codex/agents/`, `~/.config/opencode/agents/`.

## Read these first, every session

- `<rules>/general-behavior.md` — Behave.

## Load on demand, by file glob

Before editing a file matching a pattern below, read the paired rule
file first.

| Applies to | Rule file |
| --- | --- |
| `**/*.tsx` | `<rules>/frontend/colors.md` |
| `**/*.go` | `<rules>/golang/style.md` <!-- atlas:ecosystem=go --> |
| `**/use-*.ts`, `**/use-*.tsx` | `<rules>/typescript/hooks.md` <!-- atlas:ecosystem=react --> |

## Everything else

These don't declare a glob or always-apply scope — skim the one-line
purpose below and load whichever is relevant to the task:

- `<rules>/react-manual.md` — React manual. <!-- atlas:ecosystem=react -->

