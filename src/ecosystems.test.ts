import { readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { describe, expect, it } from 'vitest'
import { ECOSYSTEMS, type Ecosystem } from './lib/ecosystems'
import { parseRule } from './lib/parse'
import { skillEcosystems, walkSkillsFlat } from './lib/walk-skills'
import { contentRoot } from './paths'
import { filesUnder } from './test-utils'

const rulesDir = join(contentRoot, 'rules')
const skillsDir = join(contentRoot, 'skills')

const EXPECTED: Record<Ecosystem, { rules: string[]; skills: string[] }> = {
    typescript: {
        rules: [
            'typescript/boundary-parsing.md',
            'typescript/file-organization.md',
            'typescript/naming.md',
            'typescript/style.md',
            'typescript/testing.md',
        ],
        skills: ['tanstack-pacer', 'zod'],
    },
    react: {
        rules: [
            'typescript/hooks.md',
            'typescript/nextjs/app-router.md',
            'typescript/react-query.md',
            'typescript/tanstack-start/file-routes.md',
        ],
        skills: [
            'nextjs',
            'tanstack-form',
            'tanstack-query',
            'tanstack-start',
            'tanstack-table',
        ],
    },
    go: {
        rules: [
            'golang/naming-conventions.md',
            'golang/style.md',
            'golang/testing.md',
        ],
        skills: [],
    },
    rust: { rules: [], skills: ['rust'] },
    db: { rules: ['typescript/convex.md'], skills: ['convex', 'postgres'] },
}

const parsedRules = filesUnder(rulesDir)
    .filter((abs) => abs.endsWith('.md'))
    .map((abs) => ({ abs, rule: parseRule(abs, rulesDir) }))
const skillOwners = skillEcosystems(skillsDir)
const ruleOwners = new Map(
    parsedRules.map(({ rule }) => [rule.relPath, rule.frontmatter.ecosystem])
)
const skillFiles = walkSkillsFlat(skillsDir)
const knownSkills = new Set(skillFiles.map((file) => file.skillName))

type Owner = Ecosystem | 'core'

function skillTargets(text: string): string[] {
    const names = [
        ...text.matchAll(/`\/?([a-z0-9-]+)` skill/g),
        ...text.matchAll(/\.\.\/([a-z0-9-]+)\//g),
        ...text.matchAll(/skills\/([a-z0-9-]+)\//g),
    ].flatMap((match) => (match[1] ? [match[1]] : []))
    return names.filter((name) => knownSkills.has(name))
}

function ruleTargets(text: string): string[] {
    return [...text.matchAll(/`((?:[a-z0-9-]+\/)+[a-z0-9-]+\.md)`/g)]
        .flatMap((match) => (match[1] ? [match[1]] : []))
        .filter((path) => ruleOwners.has(path))
}

function allowed(from: Owner, to: Owner): boolean {
    return (
        to === 'core' ||
        to === from ||
        (from === 'react' && to === 'typescript')
    )
}

describe('ecosystem membership', () => {
    it('matches the agreed membership', () => {
        const actual = Object.fromEntries(
            ECOSYSTEMS.map((ecosystem) => [
                ecosystem,
                {
                    rules: parsedRules
                        .filter(
                            ({ rule }) =>
                                rule.frontmatter.ecosystem === ecosystem
                        )
                        .map(({ rule }) => rule.relPath)
                        .sort(),
                    skills: [...skillOwners]
                        .filter(([, owner]) => owner === ecosystem)
                        .map(([name]) => name)
                        .sort(),
                },
            ])
        )
        expect(actual).toEqual(EXPECTED)
    })

    it('never points from a file to an ecosystem it may not rely on', () => {
        const violations: string[] = []
        const check = (label: string, from: Owner, text: string): void => {
            for (const name of skillTargets(text)) {
                const to = skillOwners.get(name) ?? 'core'
                if (!allowed(from, to)) violations.push(`${label} -> ${name}`)
            }
            for (const path of ruleTargets(text)) {
                const to = ruleOwners.get(path) ?? 'core'
                if (!allowed(from, to)) violations.push(`${label} -> ${path}`)
            }
        }
        for (const { abs, rule } of parsedRules) {
            check(
                relative(rulesDir, abs),
                rule.frontmatter.ecosystem ?? 'core',
                readFileSync(abs, 'utf8')
            )
        }
        for (const file of skillFiles) {
            check(
                `${file.skillName}/${file.relPath}`,
                skillOwners.get(file.skillName) ?? 'core',
                file.body.toString('utf8')
            )
        }
        expect(violations).toEqual([])
    })
})
