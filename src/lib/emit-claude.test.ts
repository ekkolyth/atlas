import { describe, expect, it } from 'vitest'
import { emitClaude } from './emit-claude'

describe('emitClaude', () => {
    it('maps applyTo to a paths frontmatter list', () => {
        const out = emitClaude({
            relPath: 'typescript/convex.md',
            frontmatter: {
                description: 'Convex',
                applyTo: ['**/convex/**/*.ts', '**/convex/**/*.tsx'],
            },
            body: '# Convex\n',
        })
        expect(out.outPath).toBe('typescript/convex.md')
        expect(out.content).toBe(
            '---\npaths:\n  - "**/convex/**/*.ts"\n  - "**/convex/**/*.tsx"\n---\n\n# Convex\n'
        )
    })

    it('emits no frontmatter for an always-apply rule', () => {
        const out = emitClaude({
            relPath: 'brevity.md',
            frontmatter: { alwaysApply: true, description: 'Brevity' },
            body: '- Be terse.\n',
        })
        expect(out.content).toBe('- Be terse.\n')
    })

    it('emits no frontmatter for an unscoped rule', () => {
        const out = emitClaude({
            relPath: 'manual.md',
            frontmatter: { description: 'Manual' },
            body: '- Manual.\n',
        })
        expect(out.content).toBe('- Manual.\n')
    })
})
