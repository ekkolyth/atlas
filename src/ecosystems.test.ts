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
            'react/async-results.md',
            'react/combobox.md',
            'react/form-validation.md',
            'react/hooks.md',
            'react/mobile/component-style.md',
            'react/nextjs/app-router.md',
            'react/react-query.md',
            'react/tanstack-start/file-routes.md',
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
        rules: ['go/naming-conventions.md', 'go/style.md', 'go/testing.md'],
        skills: [],
    },
    rust: { rules: [], skills: ['rust'] },
    db: { rules: ['db/convex.md'], skills: ['convex', 'postgres'] },
    lua: { rules: ['lua/style.md'], skills: [] },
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

// a folder an earlier release shipped goes here once its last rule leaves it
const RETIRED_FOLDERS = ['golang']
const ruleFolders = new Set([
    ...RETIRED_FOLDERS,
    ...[...ruleOwners.keys()].flatMap((path) => path.split('/').slice(0, -1)),
])

// prose names a rule by its `.md` path, or without `.md` before the word "rule";
// a path that starts with any folder in the rules tree counts, so a stale or
// shortened path is still caught
function rulePaths(text: string): string[] {
    return [
        ...text.matchAll(
            /`(?:rules\/)?((?:[a-z0-9-]+\/)+[a-z0-9-]+)(?:\.md`|`\s+rules?\b)/g
        ),
    ]
        .flatMap((match) => (match[1] ? [match[1]] : []))
        .filter((path) => ruleFolders.has(path.split('/')[0] ?? ''))
        .map((path) => `${path}.md`)
}

function ruleTargets(text: string): string[] {
    return rulePaths(text).filter((path) => ruleOwners.has(path))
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

    it('keeps each rule in the folder named for its owner', () => {
        const misplaced = [...ruleOwners]
            .filter(([path, owner]) => path.split('/')[0] !== (owner ?? 'core'))
            .map(([path]) => path)
        expect(misplaced).toEqual([])
    })

    it('names only rule paths that exist', () => {
        const files = [
            ...parsedRules.map(({ abs }) => ({
                label: relative(contentRoot, abs),
                text: readFileSync(abs, 'utf8'),
            })),
            ...skillFiles.map((file) => ({
                label: `${file.skillName}/${file.relPath}`,
                text: file.body.toString('utf8'),
            })),
        ]
        const missing = files.flatMap(({ label, text }) =>
            rulePaths(text)
                .filter((path) => !ruleOwners.has(path))
                .map((path) => `${label} -> ${path}`)
        )
        expect(missing).toEqual([])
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
