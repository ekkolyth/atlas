---
"@ekkolyth/atlas": patch
---

Trim rules and skills to what agents can't infer and rewrite logging for any repo, have agents commit each finished change without waiting to be asked, add a /dev-stack skill that maps a repo's own up/down/status/reap scripts, add a guard plus Claude Code, Codex and OpenCode hooks that block raw dev servers, docker and migrations, and replace the never-start-services rule with running the stack through dev-stack commands
