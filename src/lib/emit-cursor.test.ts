import { describe, expect, it } from 'vitest'
import { emitCursor } from './emit-cursor'

describe('emitCursor', () => {
    it('applyTo → globs array + alwaysApply: false', () => {
        const out = emitCursor({
            relPath: 'typescript/style.md',
            frontmatter: {
                description: 'TS style',
                applyTo: ['**/*.ts', '**/*.tsx'],
            },
            body: '- No any.',
        })
        expect(out.outPath).toBe('typescript/style.mdc')
        expect(out.content).toContain('description: "TS style"')
        expect(out.content).toContain('globs: ["**/*.ts", "**/*.tsx"]')
        expect(out.content).toContain('alwaysApply: false')
        expect(out.content).toMatch(/---\n\n- No any\./)
    })

    it('alwaysApply: true → no globs', () => {
        const out = emitCursor({
            relPath: 'general-behavior.md',
            frontmatter: { description: 'General', alwaysApply: true },
            body: '- Behave.',
        })
        expect(out.outPath).toBe('general-behavior.mdc')
        expect(out.content).toContain('alwaysApply: true')
        expect(out.content).toContain('description: "General"')
        expect(out.content).not.toContain('globs:')
    })

    it('quotes description to allow colons safely', () => {
        const out = emitCursor({
            relPath: 'edge.md',
            frontmatter: { description: 'Next.js: server-vs-client' },
            body: 'body',
        })
        expect(out.content).toContain(
            'description: "Next.js: server-vs-client"'
        )
    })

    it('no frontmatter → alwaysApply: false, no globs, no description', () => {
        const out = emitCursor({
            relPath: 'manual.md',
            frontmatter: {},
            body: 'manual rule',
        })
        expect(out.content).toContain('alwaysApply: false')
        expect(out.content).not.toContain('globs:')
        expect(out.content).not.toContain('description:')
    })
})
