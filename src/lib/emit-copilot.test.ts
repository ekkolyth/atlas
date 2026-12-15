import { describe, expect, it } from 'vitest'
import { emitCopilot } from './emit-copilot'

describe('emitCopilot', () => {
    it('flattens path, joins globs', () => {
        const out = emitCopilot({
            relPath: 'typescript/style.md',
            frontmatter: {
                description: 'TS style',
                applyTo: ['**/*.ts', '**/*.tsx'],
            },
            body: '- No any.',
        })
        expect(out.outPath).toBe('typescript-style.instructions.md')
        expect(out.content).toContain("applyTo: '**/*.ts,**/*.tsx'")
        expect(out.content).toContain('- No any.')
    })

    it('alwaysApply: true → applyTo: **', () => {
        const out = emitCopilot({
            relPath: 'general-behavior.md',
            frontmatter: { alwaysApply: true },
            body: 'behave',
        })
        expect(out.outPath).toBe('general-behavior.instructions.md')
        expect(out.content).toContain("applyTo: '**'")
    })

    it('no applyTo / no alwaysApply → no frontmatter', () => {
        const out = emitCopilot({
            relPath: 'manual.md',
            frontmatter: {},
            body: 'manual',
        })
        expect(out.outPath).toBe('manual.instructions.md')
        expect(out.content).not.toContain('---')
        expect(out.content.trim()).toBe('manual')
    })
})
