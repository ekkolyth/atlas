import { readdirSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import matter from 'gray-matter'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'

const MAX_DESCRIPTION_LENGTH = 140
const REQUIRED_PREFIX = '[atlas] use when '

const skillsRoot = join(contentRoot, 'skills')

function findSkillFiles(dir: string): string[] {
    const found: string[] = []
    for (const name of readdirSync(dir).sort()) {
        const abs = join(dir, name)
        if (statSync(abs).isDirectory()) found.push(...findSkillFiles(abs))
        else if (name === 'SKILL.md') found.push(abs)
    }
    return found
}

describe('authored skill descriptions', () => {
    const files = findSkillFiles(skillsRoot)

    it('finds authored skills', () => {
        expect(files.length).toBeGreaterThan(0)
    })

    for (const abs of files) {
        const rel = relative(skillsRoot, abs)

        it(`${rel} fits the description contract`, () => {
            const { data } = matter.read(abs)
            const description: unknown = data.description
            if (typeof description !== 'string') {
                throw new Error(`${rel}: description missing`)
            }
            expect(description.startsWith(REQUIRED_PREFIX), description).toBe(
                true
            )
            expect(description.length, description).toBeLessThanOrEqual(
                MAX_DESCRIPTION_LENGTH
            )
        })
    }
})

describe('shipped skill names', () => {
    const files = findSkillFiles(skillsRoot)

    for (const abs of files) {
        const rel = relative(contentRoot, abs)

        it(`${rel} uses a lowercase name`, () => {
            const { data } = matter.read(abs)
            const name: unknown = data.name
            if (typeof name !== 'string') {
                throw new Error(`${rel}: name missing`)
            }
            expect(name, `${rel}: skill name must be lowercase`).toBe(
                name.toLowerCase()
            )
        })
    }
})
