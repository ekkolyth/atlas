import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { parseFrontmatter } from './parse-frontmatter'
import { walkSkillsFlat } from './walk-skills'

export interface BuildOpencodeCommandsOptions {
    contentDir: string
    outDir: string
}

// A YAML double-quoted scalar accepts JSON string escaping, so colons and
// quotes inside a description can't break the frontmatter.
function yamlString(value: string): string {
    return JSON.stringify(value)
}

// One thin wrapper per shipped skill: opencode's `/name` palette gets a
// command whose frontmatter carries the skill's own description, and whose
// body just tells the agent to go load and follow the real thing. It reads the
// same root buildSkills flattens for the opencode skills tree, so every skill
// that ships there gets a command too.
function buildOpencodeCommands(opts: BuildOpencodeCommandsOptions): {
    emitted: number
} {
    rmSync(opts.outDir, { recursive: true, force: true })
    mkdirSync(opts.outDir, { recursive: true })

    const descriptions = new Map<string, string>()
    if (existsSync(opts.contentDir)) {
        for (const sf of walkSkillsFlat(opts.contentDir)) {
            if (sf.relPath !== 'SKILL.md') continue
            const parsed = parseFrontmatter(sf.body.toString('utf8'))
            if (!parsed.ok) continue
            const description = parsed.data.description
            if (typeof description !== 'string' || description.trim() === '')
                continue
            descriptions.set(sf.skillName, description)
        }
    }

    let emitted = 0
    for (const [name, description] of descriptions) {
        const body =
            '---\n' +
            `description: ${yamlString(description)}\n` +
            '---\n\n' +
            `Load and follow the \`${name}\` skill from \`~/.agents/skills/${name}/SKILL.md\`, passing $ARGUMENTS as its arguments.\n`
        writeFileSync(join(opts.outDir, `${name}.md`), body)
        emitted++
    }
    return { emitted }
}

export { buildOpencodeCommands }
