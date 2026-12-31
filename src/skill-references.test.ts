import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs'
import { dirname, join, relative, sep } from 'node:path'
import { describe, expect, it } from 'vitest'
import { walkSkillsFlat } from './lib/walk-skills'
import { contentRoot } from './paths'
import { filesUnder } from './test-utils'

const skillsRoot = join(contentRoot, 'skills')
const PUBLIC = /^(SKILL\.md|scripts\/.+|references\/.+)$/
// k `../` segments escape a file nested `depth` levels inside its skill when
// k === depth + 1; the next segment is then a sibling skill's installed name.
const REF = /((?:\.\.\/)+)([a-z0-9-]+)\/([A-Za-z0-9_./-]*[A-Za-z0-9_-])/g
// the target of a Markdown link, inline or as a reference definition, bare or in
// angle brackets, with or without a title
const LINK =
    /(?:\]\(|^ {0,3}\[[^\]]+\]:[ \t]+)<?([A-Za-z0-9_./-]*)(?:#([^)\s>]*))?>?(?:[ \t]+(?:"[^"]*"|'[^']*'))?(?:\)|$)/gm

// the anchors GitHub gives a file's headings, which a fenced block has none of
function anchors(markdown: string): Set<string> {
    return new Set(
        [
            ...markdown
                .replace(/^ *(`{3,}|~{3,})[^\n]*\n[\s\S]*?^ *\1[`~]*$/gm, '')
                .matchAll(/^#{1,6} +(.+)$/gm),
        ].map((match) =>
            (match[1] as string)
                .trim()
                .toLowerCase()
                .replace(/[^\p{L}\p{N}_ -]/gu, '')
                .replaceAll(' ', '-')
        )
    )
}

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

    it('resolve every relative Markdown link and its anchor', () => {
        const installed = new Map(
            walkSkillsFlat(skillsRoot).map((file) => [
                `${file.skillName}/${file.relPath}`,
                file.body,
            ])
        )
        const bad: string[] = []
        let checked = 0
        for (const [from, body] of installed) {
            if (!from.endsWith('.md')) continue
            for (const match of body.toString('utf8').matchAll(LINK)) {
                const [, target = '', anchor] = match
                // a site path, or a bare word in an example such as [text](url)
                if (target.startsWith('/')) continue
                if (target ? !/[./]/.test(target) : !anchor) continue
                checked += 1
                const to = target ? join(dirname(from), target) : from
                const file = installed.get(to)
                const found = file
                    ? !anchor || anchors(file.toString('utf8')).has(anchor)
                    : !anchor &&
                      [...installed.keys()].some((path) =>
                          path.startsWith(to.endsWith('/') ? to : `${to}/`)
                      )
                if (!found) {
                    bad.push(
                        `${from} -> ${target}${anchor ? `#${anchor}` : ''}`
                    )
                }
            }
        }
        expect(checked).toBeGreaterThan(0)
        expect(bad).toEqual([])
    })

    it('name the old atlas path only where a repo still on it is handled', () => {
        const named = ['skills', 'rules'].flatMap((folder) =>
            filesUnder(join(contentRoot, folder))
                .filter((file) =>
                    readFileSync(file, 'utf8').includes('.agents/atlas')
                )
                .map((file) => relative(contentRoot, file))
        )
        expect(named.sort()).toEqual([
            'rules/core/consult-atlas-first.md',
            'skills/atlas-init/SKILL.md',
            'skills/atlas-migrate/SKILL.md',
            'skills/atlas-recall/SKILL.md',
        ])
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
