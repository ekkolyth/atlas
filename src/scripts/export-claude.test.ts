import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { gunzipSync } from 'node:zlib'
import { extract } from 'tar-stream'
import { describe, expect, it } from 'vitest'
import { exportClaude } from './export-claude'

function write(path: string, body: string): void {
    mkdirSync(join(path, '..'), { recursive: true })
    writeFileSync(path, body)
}

// A `.claude/` carrying every surface the tree accumulates: the three kinds the
// build maintains, the repo's own rule layer inside one of them, and the
// project-owned directories that live beside them.
function fixtureClaude(): string {
    const root = mkdtempSync(join(tmpdir(), 'export-claude-'))
    const claude = join(root, '.claude')
    write(join(claude, 'rules', 'general-behavior.md'), 'be terse')
    write(join(claude, 'rules', 'typescript', 'style.md'), 'no any')
    write(join(claude, 'rules', 'local', 'bun-lockfile.md'), 'ekko only')
    write(join(claude, 'rules', 'local', 'nested', 'deep.md'), 'ekko only too')
    write(join(claude, 'skills', 'commit', 'SKILL.md'), 'commit body')
    write(join(claude, 'agents', 'reviewer.md'), 'reviewer body')
    write(join(claude, 'atlas', 'context', 'decision', 'linker.md'), 'why bun')
    write(join(claude, 'atlas', 'credentials', 'creds.json'), '{"token":"x"}')
    write(join(claude, 'state', 'session.json'), '{}')
    write(join(claude, 'worktrees', 'wip', 'file.ts'), 'export {}')
    write(join(claude, 'scratch', 'notes.md'), 'scratch')
    write(join(claude, 'docs', 'plans', 'plan.md'), 'plan')
    write(join(claude, 'settings.local.json'), '{}')
    return claude
}

async function paths(tarGz: Buffer): Promise<string[]> {
    const out: string[] = []
    const ext = extract()
    ext.on('entry', (header, stream, next) => {
        out.push(header.name)
        stream.on('end', () => next())
        stream.resume()
    })
    await new Promise<void>((res, rej) => {
        ext.on('finish', () => res())
        ext.on('error', rej)
        ext.end(gunzipSync(tarGz))
    })
    return out.sort()
}

async function exportPaths(claude: string): Promise<string[]> {
    const outFile = join(mkdtempSync(join(tmpdir(), 'export-out-')), 'c.tar.gz')
    await exportClaude(claude, outFile)
    return paths(readFileSync(outFile))
}

describe('exportClaude', () => {
    it('carries only the three build-maintained kinds', async () => {
        expect(await exportPaths(fixtureClaude())).toEqual([
            '.claude/agents/reviewer.md',
            '.claude/rules/general-behavior.md',
            '.claude/rules/typescript/style.md',
            '.claude/skills/commit/SKILL.md',
        ])
    })

    it('never carries rules/local', async () => {
        const emitted = await exportPaths(fixtureClaude())
        expect(emitted.filter((p) => p.includes('/local/'))).toEqual([])
    })

    it('never carries the atlas, including its credentials', async () => {
        const emitted = await exportPaths(fixtureClaude())
        expect(emitted.filter((p) => p.includes('/atlas/'))).toEqual([])
    })

    it('never carries local state, worktrees, or settings', async () => {
        const emitted = await exportPaths(fixtureClaude())
        for (const surface of [
            'state',
            'worktrees',
            'scratch',
            'docs',
            'settings.local.json',
        ]) {
            expect(emitted.filter((p) => p.includes(surface))).toEqual([])
        }
    })

    it('tolerates a tree missing a kind entirely', async () => {
        const root = mkdtempSync(join(tmpdir(), 'export-claude-bare-'))
        const claude = join(root, '.claude')
        write(join(claude, 'rules', 'general-behavior.md'), 'be terse')
        expect(await exportPaths(claude)).toEqual([
            '.claude/rules/general-behavior.md',
        ])
    })
})
