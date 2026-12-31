import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { distRoot, pkgRoot } from './paths'

describe('Codex agent build', () => {
    it('disambiguates the MCP-memory Backend Architect agent', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })

        const standard = readFileSync(
            join(
                distRoot,
                'agents-codex',
                'agency',
                'engineering',
                'engineering-backend-architect.toml'
            ),
            'utf8'
        )
        const memory = readFileSync(
            join(
                distRoot,
                'agents-codex',
                'agency',
                'integrations',
                'mcp-memory',
                'backend-architect-with-memory.toml'
            ),
            'utf8'
        )

        expect(standard).toContain('name = "Backend Architect"')
        expect(memory).toContain('name = "Backend Architect (Memory)"')
    })
})

describe('rule frontmatter by harness', () => {
    it('scopes the Claude copy and leaves the shared copy bare', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })

        const claude = readFileSync(
            join(distRoot, 'rules', 'claude', 'db', 'convex.md'),
            'utf8'
        )
        const shared = readFileSync(
            join(distRoot, 'rules', 'codex', 'rules', 'db', 'convex.md'),
            'utf8'
        )

        expect(claude.startsWith('---\npaths:\n')).toBe(true)
        expect(claude).toContain('  - "**/convex/**/*.ts"')
        expect(shared.startsWith('---')).toBe(false)
        expect(shared).toContain('# Convex')
    })
})

describe('Zed agent build', () => {
    it('emits one router for every routed harness', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })

        const read = (agent: string) =>
            readFileSync(join(distRoot, 'rules', agent, 'AGENTS.md'), 'utf8')
        const zed = read('zed')

        expect(zed).toContain('`~/.agents/skills/`')
        expect(zed).toContain('`.agents/rules/local/`')
        expect(zed).toContain('Zed → `.agents/rules/`')
        expect(zed).not.toContain('.zed/rules')
        expect(zed).not.toContain('.agents/agents')
        expect(read('codex')).toBe(zed)
        expect(read('opencode')).toBe(zed)
    })

    it('requires the exposed plan tool and preserves whole-list updates', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })

        const rule = readFileSync(
            join(
                distRoot,
                'rules',
                'zed',
                'rules',
                'core',
                'general-behavior.md'
            ),
            'utf8'
        )

        expect(rule).toMatch(/Call the exposed\s+plan\/todo tool immediately/)
        expect(rule).toContain(
            'complete `{ content, status, priority }[]` array on every update'
        )
    })
})

describe('dev-stack build', () => {
    it('ships the skill with its guard, contract, and templates', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })
        const skill = join(distRoot, 'skills', 'dev-stack')
        for (const file of [
            'SKILL.md',
            'scripts/dev-stack-guard.sh',
            'references/contract.md',
            'templates/claude-settings.json',
            'templates/codex-hooks.json',
            'templates/opencode-plugin.ts',
        ]) {
            expect(existsSync(join(skill, file)), file).toBe(true)
        }
        expect(
            statSync(join(skill, 'scripts/dev-stack-guard.sh')).mode & 0o111
        ).not.toBe(0)
    })

    it('lists dev-stack in the atlas-init tools domain table', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })
        const tools = readFileSync(
            join(distRoot, 'skills', 'atlas-init', 'references', 'tools.md'),
            'utf8'
        )
        expect(tools).toContain(
            '| `dev-stack` | running the app and its services for local work and tests |'
        )
        expect(tools).toContain(
            'Keep every other frontmatter key the existing entry carries'
        )
    })

    it('ships the running-the-app rule in place of the processes section', () => {
        execFileSync('bun', ['run', 'src/build.ts'], {
            cwd: pkgRoot,
            stdio: 'pipe',
        })
        const rule = readFileSync(
            join(
                distRoot,
                'rules',
                'zed',
                'rules',
                'core',
                'general-behavior.md'
            ),
            'utf8'
        )
        expect(rule).toContain('## Running the app and its services')
        expect(rule).toContain(
            "only through the repo's dev-stack commands in `.atlas/tools/dev-stack.md`"
        )
        expect(rule).not.toContain('## Processes, services, and external APIs')
    })

    it('leaves no never-start-servers wording that contradicts the rule (decision 24a)', () => {
        const read = (path: string) =>
            readFileSync(join(pkgRoot, 'content', path), 'utf8')
        expect(read('rules/core/verification.md')).not.toContain(
            'A dev server is never the'
        )
        expect(read('rules/core/verification.md')).not.toContain(
            'Never start the dev environment yourself'
        )
        expect(read('skills/pr-merge/SKILL.md')).not.toContain(
            'Processes, services, and external APIs'
        )
        expect(read('skills/implement/SKILL.md')).not.toContain(
            'Never start them and never ask to'
        )
        expect(read('skills/implement/implementer.md')).not.toContain(
            'never start them, never ask'
        )
    })
})
