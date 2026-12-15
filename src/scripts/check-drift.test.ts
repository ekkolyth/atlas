import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { emitClaude } from '../lib/emit-claude'
import { parseRule } from '../lib/parse'
import { check } from './check-drift'

function write(path: string, body: string): void {
    mkdirSync(join(path, '..'), { recursive: true })
    writeFileSync(path, body)
}

function fixture(): { project: string; src: string } {
    const root = mkdtempSync(join(tmpdir(), 'check-drift-'))
    const src = join(root, 'src')
    write(
        join(src, 'github-ci.md'),
        '---\ndescription: "ci"\napplyTo: ".github/workflows/*.yml"\n---\n\n# GitHub CI\n'
    )
    write(
        join(src, 'writing.md'),
        '---\ndescription: "writing"\nalwaysApply: true\n---\n\n# Writing\n'
    )
    const project = join(root, 'project', '.claude', 'rules')
    for (const name of ['github-ci.md', 'writing.md']) {
        const installed = emitClaude(parseRule(join(src, name), src))
        write(join(project, name), installed.content)
    }
    return { project, src }
}

describe('check', () => {
    it('reports a project holding the installed rules as clean', () => {
        const { project, src } = fixture()

        const report = check('project', project, src)

        expect(report.diverged).toEqual([])
        expect(report.missing).toEqual([])
    })

    it('reports a scoped rule whose body was edited in the project', () => {
        const { project, src } = fixture()
        write(
            join(project, 'github-ci.md'),
            '---\npaths:\n  - ".github/workflows/*.yml"\n---\n\n# GitHub CI\n\nedited\n'
        )

        const report = check('project', project, src)

        expect(report.diverged).toEqual(['github-ci.md'])
    })
})
