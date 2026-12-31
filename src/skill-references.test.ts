import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, relative, sep } from 'node:path'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'
import { filesUnder } from './test-utils'

const skillsRoot = join(contentRoot, 'skills')
const PUBLIC = /^(SKILL\.md|scripts\/.+|references\/.+)$/
// k `../` segments escape a file nested `depth` levels inside its skill when
// k === depth + 1; the next segment is then a sibling skill's installed name.
const REF = /((?:\.\.\/)+)([a-z0-9-]+)\/([A-Za-z0-9_./-]*[A-Za-z0-9_-])/g
// A Markdown link to a file: no scheme, no bare anchor, no placeholder.
const LINK = /\]\((?![a-z]+:|#|\/)([A-Za-z0-9_./-]+\.[a-z]+)(?:#[^)]*)?\)/g

function skillDirs(dir: string): string[] {
    if (existsSync(join(dir, 'SKILL.md'))) return [dir]
    return readdirSync(dir)
        .map((name) => join(dir, name))
        .filter((path) => statSync(path).isDirectory())
        .flatMap(skillDirs)
}

// Skills install flat by directory name, so nested sources (codebase-quality/…) resolve by name.
const skills = new Map(
    skillDirs(skillsRoot).map((dir) => [dir.split(sep).at(-1) as string, dir])
)

describe('cross-skill references', () => {
    it('reach only a sibling skill’s SKILL.md, scripts/, or references/', () => {
        const bad: string[] = []
        for (const [name, dir] of skills) {
            for (const file of filesUnder(dir)) {
                const depth = relative(dir, file).split(sep).length - 1
                for (const match of readFileSync(file, 'utf8').matchAll(REF)) {
                    const [, ups, skill, path] = match as unknown as [
                        string,
                        string,
                        string,
                        string,
                    ]
                    const levels = ups.length / 3
                    if (levels <= depth) {
                        // Stays inside this skill: the file must exist.
                        const local = join(
                            dirname(file),
                            `${ups}${skill}/${path}`
                        )
                        if (!existsSync(local)) {
                            bad.push(
                                `${name}/${relative(dir, file)} -> ${relative(dir, local)}`
                            )
                        }
                        continue
                    }
                    if (levels !== depth + 1 || skill === name) continue
                    const target = skills.get(skill)
                    // Unknown names are prose examples (secure's ../../etc/passwd), not skill links.
                    if (!target) continue
                    if (!PUBLIC.test(path) || !existsSync(join(target, path))) {
                        bad.push(
                            `${name}/${relative(dir, file)} -> ${skill}/${path}`
                        )
                    }
                }
            }
        }
        expect(bad).toEqual([])
    })

    it('resolve every relative Markdown link', () => {
        const bad: string[] = []
        for (const [name, dir] of skills) {
            for (const file of filesUnder(dir).filter((path) =>
                path.endsWith('.md')
            )) {
                for (const match of readFileSync(file, 'utf8').matchAll(LINK)) {
                    const target = match[1] as string
                    // Resolve against the flat install layout, so a link to
                    // another skill goes through that skill's source folder.
                    const [skill, ...path] = join(
                        name,
                        dirname(relative(dir, file)),
                        target
                    ).split(sep)
                    const owner = skills.get(skill as string)
                    if (!owner || !existsSync(join(owner, ...path))) {
                        bad.push(`${name}/${relative(dir, file)} -> ${target}`)
                    }
                }
            }
        }
        expect(bad).toEqual([])
    })

    it('never copies a script between skills', () => {
        const owners = new Map<string, string>()
        const copies: string[] = []
        for (const [name, dir] of skills) {
            const scripts = join(dir, 'scripts')
            if (!existsSync(scripts)) continue
            for (const file of filesUnder(scripts)) {
                const hash = createHash('sha256')
                    .update(readFileSync(file))
                    .digest('hex')
                const owner = owners.get(hash)
                if (owner && owner !== name) {
                    copies.push(
                        `${name}/${relative(dir, file)} duplicates ${owner}`
                    )
                } else owners.set(hash, name)
            }
        }
        expect(copies).toEqual([])
    })
})
