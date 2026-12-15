import { describe, expect, it } from 'vitest'
import { emitShared } from './emit-shared'

describe('emitShared', () => {
    it('emits the body alone, never frontmatter', () => {
        const out = emitShared({
            relPath: 'typescript/style.md',
            frontmatter: { description: 'TS style', applyTo: ['**/*.ts'] },
            body: '# TypeScript\n\n- No any.\n',
        })
        expect(out.outPath).toBe('typescript/style.md')
        expect(out.content).toBe('# TypeScript\n\n- No any.\n')
    })

    it('appends a trailing newline when the body lacks one', () => {
        const out = emitShared({
            relPath: 'brevity.md',
            frontmatter: { alwaysApply: true },
            body: '- Be terse.',
        })
        expect(out.content).toBe('- Be terse.\n')
    })
})
