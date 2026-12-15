import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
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
            join(distRoot, 'rules', 'claude', 'typescript', 'convex.md'),
            'utf8'
        )
        const shared = readFileSync(
            join(
                distRoot,
                'rules',
                'codex',
                'rules',
                'typescript',
                'convex.md'
            ),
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
            join(distRoot, 'rules', 'zed', 'rules', 'general-behavior.md'),
            'utf8'
        )

        expect(rule).toMatch(/Call the exposed\s+plan\/todo tool immediately/)
        expect(rule).toContain(
            'complete `{ content, status, priority }[]` array on every update'
        )
    })
})
