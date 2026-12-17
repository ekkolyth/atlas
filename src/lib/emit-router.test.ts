import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { pkgRoot } from '../paths'
import { emitRouter, type RouterPaths } from './emit-router'
import type { ParsedRule } from './parse'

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

    it('points skills and sub-agents at the home folders atlas install installs', () => {
        const out = emitRouter([], paths)
        expect(out).toContain('`atlas install`')
        expect(out).toContain('`~/.agents/skills/`')
        expect(out).toContain('`~/.codex/agents/`')
        expect(out).toContain('`~/.config/opencode/agents/`')
        expect(out).not.toContain('.agents/agents')
    })

    it('matches the router contract sample', () => {
        const rules: ParsedRule[] = [
            {
                relPath: 'general-behavior.md',
                frontmatter: { alwaysApply: true, description: 'Behave.' },
                body: 'b',
            },
            {
                relPath: 'frontend/colors.md',
                frontmatter: { applyTo: ['**/*.tsx'], description: 'Colors.' },
                body: 'b',
            },
            {
                relPath: 'golang/style.md',
                frontmatter: {
                    applyTo: ['**/*.go'],
                    description: 'Go style.',
                    ecosystem: 'go',
                },
                body: 'b',
            },
            {
                relPath: 'typescript/hooks.md',
                frontmatter: {
                    applyTo: ['**/use-*.ts', '**/use-*.tsx'],
                    description: 'Hooks.',
                    ecosystem: 'react',
                },
                body: 'b',
            },
            {
                relPath: 'react-manual.md',
                frontmatter: {
                    description: 'React manual.',
                    ecosystem: 'react',
                },
                body: 'b',
            },
        ]
        const sample = readFileSync(
            join(
                pkgRoot,
                'cli',
                'tests',
                'testdata',
                'contracts',
                'router-agents.md'
            ),
            'utf8'
        )
        expect(emitRouter(rules, paths)).toBe(sample)
    })

    it('leaves core lines unmarked', () => {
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
        expect(out).toContain(
            '| `**/*.ts`, `**/*.tsx` | `<rules>/typescript/style.md` |'
        )
        expect(out).not.toContain('atlas:ecosystem=')
    })
})
