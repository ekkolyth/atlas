import { describe, expect, it } from 'vitest'
import { emitRouter, type RouterPaths } from './emit-router'

const paths: RouterPaths = {
    harnesses: [
        { name: 'Codex', rulesDir: '.codex/rules' },
        { name: 'OpenCode', rulesDir: '.opencode/rules' },
        { name: 'Zed', rulesDir: '.agents/rules' },
    ],
    localDir: '.agents/rules/local',
}

describe('emitRouter', () => {
    it('lists always-apply rules under the always-read section', () => {
        const out = emitRouter(
            [
                {
                    relPath: 'general-behavior.md',
                    frontmatter: { alwaysApply: true, description: 'Behave.' },
                    body: '- Behave.',
                },
            ],
            paths
        )
        expect(out).toMatch(/^# Ekko Agent Instructions/)
        expect(out).toContain('## Read these first, every session')
        expect(out).toContain('- `<rules>/general-behavior.md` — Behave.')
    })

    it('lists applyTo rules in the glob table', () => {
        const out = emitRouter(
            [
                {
                    relPath: 'typescript/style.md',
                    frontmatter: {
                        applyTo: ['**/*.ts', '**/*.tsx'],
                        description: 'TS style.',
                    },
                    body: '- No any.',
                },
            ],
            paths
        )
        expect(out).toContain('## Load on demand, by file glob')
        expect(out).toContain(
            '| `**/*.ts`, `**/*.tsx` | `<rules>/typescript/style.md` |'
        )
    })

    it('falls back to a title-cased filename when description is missing', () => {
        const out = emitRouter(
            [
                {
                    relPath: 'research-before-proposing.md',
                    frontmatter: { alwaysApply: true },
                    body: 'body',
                },
            ],
            paths
        )
        expect(out).toContain(
            '- `<rules>/research-before-proposing.md` — Research Before Proposing'
        )
    })

    it('puts unscoped rules under everything else', () => {
        const out = emitRouter(
            [
                {
                    relPath: 'manual.md',
                    frontmatter: { description: 'Manual rule.' },
                    body: 'manual rule',
                },
            ],
            paths
        )
        expect(out).toContain('## Everything else')
        expect(out).toContain('- `<rules>/manual.md` — Manual rule.')
        expect(out).not.toContain('Read these first')
        expect(out).not.toContain('Load on demand')
    })

    it('sorts rules by relPath within each section', () => {
        const out = emitRouter(
            [
                {
                    relPath: 'zzz.md',
                    frontmatter: { alwaysApply: true },
                    body: 'z',
                },
                {
                    relPath: 'aaa.md',
                    frontmatter: { alwaysApply: true },
                    body: 'a',
                },
            ],
            paths
        )
        const aIdx = out.indexOf('aaa.md')
        const zIdx = out.indexOf('zzz.md')
        expect(aIdx).toBeGreaterThan(-1)
        expect(zIdx).toBeGreaterThan(aIdx)
    })

    it('names the local layer as outranking the shipped rules', () => {
        const out = emitRouter([], paths)
        expect(out).toContain('`.agents/rules/local/`')
        expect(out).toContain('win over any file listed below')
    })

    it('points skills and sub-agents at the home folders ekko cfg agents installs', () => {
        const out = emitRouter([], paths)
        expect(out).toContain('`ekko cfg agents`')
        expect(out).toContain('`~/.agents/skills/`')
        expect(out).toContain('`~/.codex/agents/`')
        expect(out).toContain('`~/.config/opencode/agents/`')
        expect(out).not.toContain('.agents/agents')
    })
})
