import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { skillEcosystems, walkSkillsFlat } from './walk-skills'

function fixture(): string {
    const root = mkdtempSync(join(tmpdir(), 'walk-skills-'))
    // Flat: <root>/commit/SKILL.md
    mkdirSync(join(root, 'commit'), { recursive: true })
    writeFileSync(join(root, 'commit', 'SKILL.md'), 'commit body')
    // Nested: <root>/domain-knowledge/establish/SKILL.md + sibling resource
    mkdirSync(join(root, 'domain-knowledge', 'establish'), { recursive: true })
    writeFileSync(
        join(root, 'domain-knowledge', 'establish', 'SKILL.md'),
        'establish body'
    )
    writeFileSync(
        join(root, 'domain-knowledge', 'establish', 'PKL-SETUP.md'),
        'pkl notes'
    )
    // Group dir has a README.md but no SKILL.md — should NOT be emitted
    writeFileSync(join(root, 'domain-knowledge', 'README.md'), 'group readme')
    return root
}

describe('walkSkillsFlat', () => {
    it('emits skill files at depth-1 regardless of source nesting', () => {
        const root = fixture()
        const out = walkSkillsFlat(root)
        const paths = out.map((f) => `${f.skillName}/${f.relPath}`)
        expect(paths).toEqual([
            'commit/SKILL.md',
            'establish/PKL-SETUP.md',
            'establish/SKILL.md',
        ])
    })

    it('output is deterministically sorted', () => {
        const root = fixture()
        const a = walkSkillsFlat(root).map((f) => `${f.skillName}/${f.relPath}`)
        const b = walkSkillsFlat(root).map((f) => `${f.skillName}/${f.relPath}`)
        expect(a).toEqual(b)
        expect(a).toEqual([...a].sort())
    })

    it('does not emit files from group dirs that lack a SKILL.md', () => {
        const root = fixture()
        const out = walkSkillsFlat(root)
        expect(out.find((f) => f.relPath === 'README.md')).toBeUndefined()
    })
})

describe('skillEcosystems', () => {
    it('maps tagged skills by installed name', () => {
        const root = fixture()
        writeFileSync(
            join(root, 'domain-knowledge', 'establish', 'SKILL.md'),
            '---\nname: establish\necosystem: go\n---\nbody'
        )
        expect(skillEcosystems(root)).toEqual(new Map([['establish', 'go']]))
    })

    it('rejects an unknown ecosystem in SKILL.md', () => {
        const root = fixture()
        writeFileSync(
            join(root, 'commit', 'SKILL.md'),
            '---\nname: commit\necosystem: cobol\n---\nbody'
        )
        expect(() => skillEcosystems(root)).toThrow(
            /commit\/SKILL\.md: unknown ecosystem "cobol"/
        )
    })
})
