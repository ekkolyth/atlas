import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { parseRule, RuleParseError } from './parse'

function tmpRule(content: string, rel = 'typescript/style.md') {
    const root = mkdtempSync(join(tmpdir(), 'atlas-parse-'))
    const abs = join(root, rel)
    mkdirSync(join(root, 'typescript'), { recursive: true })
    writeFileSync(abs, content, 'utf8')
    return { root, abs }
}

describe('parseRule', () => {
    it('parses description + applyTo (comma-split into array)', () => {
        const { root, abs } = tmpRule(
            `---\ndescription: TS style\napplyTo: "**/*.ts,**/*.tsx"\n---\n\n- No any.\n`
        )
        const parsed = parseRule(abs, root)
        expect(parsed.relPath).toBe('typescript/style.md')
        expect(parsed.frontmatter.description).toBe('TS style')
        expect(parsed.frontmatter.applyTo).toEqual(['**/*.ts', '**/*.tsx'])
        expect(parsed.frontmatter.alwaysApply).toBeUndefined()
        expect(parsed.body.trim()).toBe('- No any.')
    })

    it('parses alwaysApply: true', () => {
        const { root, abs } = tmpRule(`---\nalwaysApply: true\n---\n\nbody\n`)
        const parsed = parseRule(abs, root)
        expect(parsed.frontmatter.alwaysApply).toBe(true)
        expect(parsed.frontmatter.applyTo).toBeUndefined()
    })

    it('parses ecosystem', () => {
        const { root, abs } = tmpRule(
            `---\necosystem: react\napplyTo: "**/*.tsx"\n---\n\nbody\n`
        )
        expect(parseRule(abs, root).frontmatter.ecosystem).toBe('react')
    })

    it('leaves ecosystem undefined when absent', () => {
        const { root, abs } = tmpRule(
            `---\ndescription: TS style\napplyTo: "**/*.ts"\n---\n\nbody\n`
        )
        expect(parseRule(abs, root).frontmatter.ecosystem).toBeUndefined()
    })

    it('rejects an unknown ecosystem', () => {
        const { root, abs } = tmpRule(`---\necosystem: python\n---\n\nbody\n`)
        expect(() => parseRule(abs, root)).toThrow(
            /typescript\/style\.md: unknown ecosystem "python"/
        )
    })

    it('rejects applyTo + alwaysApply: true together', () => {
        const { root, abs } = tmpRule(
            `---\napplyTo: "**/*.ts"\nalwaysApply: true\n---\n\nbody\n`
        )
        expect(() => parseRule(abs, root)).toThrow(RuleParseError)
    })

    it('treats a missing frontmatter block as no frontmatter', () => {
        const { root, abs } = tmpRule(`# body only\n`)
        const parsed = parseRule(abs, root)
        expect(parsed.frontmatter).toEqual({})
        expect(parsed.body.trim()).toBe('# body only')
    })
})
