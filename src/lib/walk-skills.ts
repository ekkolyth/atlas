import { readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, join, relative } from 'node:path'
import { type Ecosystem, parseEcosystem } from './ecosystems'
import { parseFrontmatter } from './parse-frontmatter'

export interface SkillFile {
    absPath: string
    body: Buffer
    mode: number
    relPath: string
    skillName: string
}

function isSkillDir(abs: string): boolean {
    try {
        return statSync(join(abs, 'SKILL.md')).isFile()
    } catch {
        return false
    }
}

function listFilesUnder(abs: string): string[] {
    const out: string[] = []
    for (const name of readdirSync(abs)) {
        const child = join(abs, name)
        if (statSync(child).isDirectory()) out.push(...listFilesUnder(child))
        else out.push(child)
    }
    return out
}

function findSkillDirs(root: string): string[] {
    const out: string[] = []
    if (isSkillDir(root)) {
        out.push(root)
        return out
    }
    for (const name of readdirSync(root)) {
        const child = join(root, name)
        if (!statSync(child).isDirectory()) continue
        out.push(...findSkillDirs(child))
    }
    return out
}

export function walkSkillsFlat(contentSkillsRoot: string): SkillFile[] {
    const skills = findSkillDirs(contentSkillsRoot)
    const out: SkillFile[] = []
    for (const skillAbs of skills) {
        const skillName = basename(skillAbs)
        for (const absPath of listFilesUnder(skillAbs)) {
            const stat = statSync(absPath)
            out.push({
                skillName,
                relPath: relative(skillAbs, absPath),
                absPath,
                body: readFileSync(absPath),
                mode: stat.mode & 0o777,
            })
        }
    }
    out.sort((a, b) =>
        a.skillName === b.skillName
            ? a.relPath.localeCompare(b.relPath)
            : a.skillName.localeCompare(b.skillName)
    )
    return out
}

export function skillEcosystems(
    contentSkillsRoot: string
): Map<string, Ecosystem> {
    const out = new Map<string, Ecosystem>()
    for (const skillAbs of findSkillDirs(contentSkillsRoot)) {
        const name = basename(skillAbs)
        const parsed = parseFrontmatter(
            readFileSync(join(skillAbs, 'SKILL.md'), 'utf8')
        )
        if (!parsed.ok) throw new Error(`${name}/SKILL.md: ${parsed.reason}`)
        const ecosystem = parseEcosystem(
            parsed.data.ecosystem,
            `${name}/SKILL.md`
        )
        if (ecosystem) out.set(name, ecosystem)
    }
    return out
}
