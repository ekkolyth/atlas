import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import matter from 'gray-matter'
import { describe, expect, it } from 'vitest'
import { buildOpencodeCommands } from './build-opencode-commands'

function fixtureDir(prefix: string): string {
    return mkdtempSync(join(tmpdir(), prefix))
}

describe('buildOpencodeCommands', () => {
    it('emits one command file per shipped skill', () => {
        const content = fixtureDir('opencode-commands-content-')
        const out = fixtureDir('opencode-commands-out-')

        mkdirSync(join(content, 'commit'), { recursive: true })
        writeFileSync(
            join(content, 'commit', 'SKILL.md'),
            '---\nname: commit\ndescription: "Lint, format, stage, and commit: touched files."\n---\n\nbody\n'
        )
        mkdirSync(join(content, 'design'), { recursive: true })
        writeFileSync(
            join(content, 'design', 'SKILL.md'),
            '---\nname: design\ndescription: Explore, build, and refine UI.\n---\n\nbody\n'
        )

        const result = buildOpencodeCommands({
            contentDir: content,
            outDir: out,
        })

        expect(result.emitted).toBe(2)
        const commit = readFileSync(join(out, 'commit.md'), 'utf8')
        expect(matter(commit).data.description).toBe(
            'Lint, format, stage, and commit: touched files.'
        )
        expect(commit).toContain('`~/.agents/skills/commit/SKILL.md`')
        expect(commit).toContain('$ARGUMENTS')
        const design = readFileSync(join(out, 'design.md'), 'utf8')
        expect(matter(design).data.description).toBe(
            'Explore, build, and refine UI.'
        )
    })

    it('yaml-escapes a description carrying quotes and colons', () => {
        const content = fixtureDir('opencode-commands-content-')
        const out = fixtureDir('opencode-commands-out-')

        mkdirSync(join(content, 'tricky'), { recursive: true })
        writeFileSync(
            join(content, 'tricky', 'SKILL.md'),
            '---\nname: tricky\ndescription: "Use when: the user says \\"go\\"."\n---\n\nbody\n'
        )

        const result = buildOpencodeCommands({
            contentDir: content,
            outDir: out,
        })

        expect(result.emitted).toBe(1)
        const emitted = readFileSync(join(out, 'tricky.md'), 'utf8')
        expect(matter(emitted).data.description).toBe(
            'Use when: the user says "go".'
        )
    })

    it('skips a skill with no description', () => {
        const content = fixtureDir('opencode-commands-content-')
        const out = fixtureDir('opencode-commands-out-')

        mkdirSync(join(content, 'nodesc'), { recursive: true })
        writeFileSync(
            join(content, 'nodesc', 'SKILL.md'),
            '---\nname: nodesc\n---\n\nbody\n'
        )

        const result = buildOpencodeCommands({
            contentDir: content,
            outDir: out,
        })

        expect(result.emitted).toBe(0)
    })
})
