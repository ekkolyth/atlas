import { createHash } from 'node:crypto'
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { gunzipSync } from 'node:zlib'
import { extract } from 'tar-stream'
import { describe, expect, it } from 'vitest'
import { emptyByEcosystem } from './lib/ecosystems'
import { pkgRoot } from './paths'
import {
    ATLAS_AGENTS,
    type AtlasAgent,
    buildTarball,
    entryCoversPath,
} from './tarball'

// Build a fake `dist/` layout (matches what the atlas build produces):
//   dist/rules/<agent>/<files>
//   dist/skills/<skill>/<files>
//   dist/agents/<files>
function fixtureDist(): string {
    const root = mkdtempSync(join(tmpdir(), 'tarball-dist-'))
    for (const agent of [
        'claude',
        'cursor',
        'opencode',
        'codex',
        'copilot',
        'zed',
    ] as const) {
        mkdirSync(join(root, 'rules', agent), { recursive: true })
    }
    mkdirSync(join(root, 'skills', 'commit'), { recursive: true })
    mkdirSync(join(root, 'skills', 'establish'), { recursive: true })
    mkdirSync(join(root, 'agents'), { recursive: true })
    writeFileSync(join(root, 'rules', 'claude', 'style.md'), 'be terse')
    writeFileSync(join(root, 'rules', 'cursor', 'style.md'), 'be terse')
    writeFileSync(join(root, 'rules', 'opencode', 'AGENTS.md'), 'opencode root')
    writeFileSync(join(root, 'rules', 'codex', 'AGENTS.md'), 'codex root')
    writeFileSync(join(root, 'rules', 'copilot', 'style.md'), 'be terse')
    writeFileSync(join(root, 'rules', 'zed', 'AGENTS.md'), 'zed root')
    mkdirSync(join(root, 'rules', 'zed', 'rules'), { recursive: true })
    writeFileSync(join(root, 'rules', 'zed', 'rules', 'style.md'), 'be terse')
    writeFileSync(join(root, 'skills', 'commit', 'SKILL.md'), 'commit body')
    writeFileSync(
        join(root, 'skills', 'establish', 'SKILL.md'),
        'establish body'
    )
    const e = emptyByEcosystem
    writeFileSync(
        join(root, 'ecosystems.json'),
        JSON.stringify({
            rules: {
                claude: e(),
                cursor: e(),
                opencode: e(),
                codex: e(),
                copilot: e(),
                zed: e(),
            },
            skills: e(),
        })
    )
    return root
}

function ecosystemDist(): string {
    const root = fixtureDist()
    const files = [
        'rules/opencode/rules/typescript/style.md',
        'rules/claude/typescript/style.md',
        'rules/copilot/typescript-style.instructions.md',
        'skills/nextjs/SKILL.md',
        'commands-opencode/nextjs.md',
    ]
    for (const file of files) {
        mkdirSync(join(root, file, '..'), { recursive: true })
        writeFileSync(join(root, file), 'body')
    }
    const e = emptyByEcosystem
    const rules = {
        claude: { ...e(), typescript: ['typescript/style.md'] },
        cursor: e(),
        opencode: { ...e(), typescript: ['rules/typescript/style.md'] },
        codex: e(),
        copilot: {
            ...e(),
            typescript: ['typescript-style.instructions.md'],
        },
        zed: e(),
    }
    writeFileSync(
        join(root, 'ecosystems.json'),
        JSON.stringify({ rules, skills: { ...e(), react: ['nextjs'] } })
    )
    return root
}

function listedPaths(manifestText: string): string[] {
    const manifest: unknown = JSON.parse(manifestText)
    if (typeof manifest !== 'object' || manifest === null) return []
    const ecosystems: unknown = Reflect.get(manifest, 'ecosystems')
    if (typeof ecosystems !== 'object' || ecosystems === null) return []
    return Object.values(ecosystems)
        .flat()
        .filter((path): path is string => typeof path === 'string')
}

async function entries(tarGz: Buffer): Promise<Map<string, string>> {
    const tar = gunzipSync(tarGz)
    const out = new Map<string, string>()
    const ext = extract()
    ext.on('entry', (header, stream, next) => {
        const chunks: Uint8Array[] = []
        stream.on('data', (c) => {
            if (!(c instanceof Uint8Array)) {
                throw new TypeError('tar stream emitted a non-binary chunk')
            }
            chunks.push(c)
        })
        stream.on('end', () => {
            out.set(header.name, Buffer.concat(chunks).toString('utf8'))
            next()
        })
        stream.resume()
    })
    await new Promise<void>((res, rej) => {
        ext.on('finish', () => res())
        ext.on('error', rej)
        ext.end(tar)
    })
    return out
}

describe('buildTarball', () => {
    it('ships OpenCode config only in its own bundle', async () => {
        const dist = fixtureDist()
        mkdirSync(join(dist, 'config'), { recursive: true })
        writeFileSync(
            join(dist, 'config', 'opencode.json'),
            '{"instructions":[]}'
        )
        for (const agent of [
            'claude',
            'cursor',
            'copilot',
            'codex',
            'opencode',
            'zed',
        ] as const) {
            const { tarGz } = await buildTarball({ agent, distFrom: dist })
            expect((await entries(tarGz)).has('config/opencode.json')).toBe(
                agent === 'opencode'
            )
        }
    })
    it('claude tarball includes rules + skills + agents, skills flattened', async () => {
        const dist = fixtureDist()
        const { tarGz, manifest } = await buildTarball({
            agent: 'claude',
            distFrom: dist,
        })
        const paths = [...(await entries(tarGz)).keys()].sort()
        expect(paths).toEqual([
            'ecosystems.json',
            'rules/style.md',
            'skills/commit/SKILL.md',
            'skills/establish/SKILL.md',
        ])
        expect(manifest.agent).toBe('claude')
        expect(manifest.fileCount).toBe(4)
        expect(manifest.totalBytes).toBe(tarGz.byteLength)
        expect(manifest.files.map((f) => f.path).sort()).toEqual(paths)
    })

    it('zed tarball includes rules + skills + agents, skills flattened', async () => {
        const dist = fixtureDist()
        const { tarGz, manifest } = await buildTarball({
            agent: 'zed',
            distFrom: dist,
        })
        const paths = [...(await entries(tarGz)).keys()].sort()
        expect(paths).toEqual([
            'ecosystems.json',
            'rules/AGENTS.md',
            'rules/rules/style.md',
            'skills/commit/SKILL.md',
            'skills/establish/SKILL.md',
        ])
        expect(manifest.agent).toBe('zed')
        expect(manifest.fileCount).toBe(5)
    })

    it('cursor tarball includes rules + skills, skills flattened', async () => {
        const dist = fixtureDist()
        const { tarGz, manifest } = await buildTarball({
            agent: 'cursor',
            distFrom: dist,
        })
        const paths = [...(await entries(tarGz)).keys()].sort()
        expect(paths).toEqual([
            'ecosystems.json',
            'rules/style.md',
            'skills/commit/SKILL.md',
            'skills/establish/SKILL.md',
        ])
        expect(manifest.fileCount).toBe(4)
    })

    it('cursor and zed tarballs carry no sub-agents', async () => {
        const dist = fixtureDist()
        writeFileSync(join(dist, 'agents', 'reviewer.md'), 'reviewer body')
        // codex and opencode read sub-agents from their own transformed
        // output dirs, not the shared `agents/` tree — see collectAgents.
        mkdirSync(join(dist, 'agents-codex'), { recursive: true })
        writeFileSync(
            join(dist, 'agents-codex', 'reviewer.md'),
            'reviewer body'
        )
        mkdirSync(join(dist, 'agents-opencode'), { recursive: true })
        writeFileSync(
            join(dist, 'agents-opencode', 'reviewer.md'),
            'reviewer body'
        )
        const cursor = await buildTarball({ agent: 'cursor', distFrom: dist })
        const zed = await buildTarball({ agent: 'zed', distFrom: dist })
        expect([...(await entries(cursor.tarGz)).keys()]).not.toContain(
            'agents/reviewer.md'
        )
        expect([...(await entries(zed.tarGz)).keys()]).not.toContain(
            'agents/reviewer.md'
        )
        for (const agent of ['claude', 'codex', 'opencode'] as const) {
            const built = await buildTarball({ agent, distFrom: dist })
            expect([...(await entries(built.tarGz)).keys()]).toContain(
                'agents/reviewer.md'
            )
        }
    })

    it('copilot tarball is rules-only', async () => {
        const dist = fixtureDist()
        const { tarGz } = await buildTarball({
            agent: 'copilot',
            distFrom: dist,
        })
        const paths = [...(await entries(tarGz)).keys()]
        expect(paths).toEqual(['ecosystems.json', 'rules/style.md'])
    })

    it('opencode tarball includes the AGENTS.md root rule', async () => {
        const dist = fixtureDist()
        const { tarGz } = await buildTarball({
            agent: 'opencode',
            distFrom: dist,
        })
        const m = await entries(tarGz)
        expect(m.get('rules/AGENTS.md')).toBe('opencode root')
    })

    it('opencode tarball packs the commands tree', async () => {
        const dist = fixtureDist()
        mkdirSync(join(dist, 'commands-opencode'), { recursive: true })
        writeFileSync(
            join(dist, 'commands-opencode', 'commit.md'),
            'commit command'
        )
        const { tarGz, manifest } = await buildTarball({
            agent: 'opencode',
            distFrom: dist,
        })
        const m = await entries(tarGz)
        expect(m.get('commands/commit.md')).toBe('commit command')
        expect(manifest.files.map((f) => f.path)).toContain(
            'commands/commit.md'
        )
    })

    it('other agents carry no commands tree', async () => {
        const dist = fixtureDist()
        mkdirSync(join(dist, 'commands-opencode'), { recursive: true })
        writeFileSync(
            join(dist, 'commands-opencode', 'commit.md'),
            'commit command'
        )
        const claude = await buildTarball({ agent: 'claude', distFrom: dist })
        const paths = [...(await entries(claude.tarGz)).keys()]
        expect(paths.some((p) => p.startsWith('commands/'))).toBe(false)
    })

    // rules/local/** is the consuming repo's own layer and outranks the
    // shipped one on conflict, so a tarball carrying the authoring repo's copy
    // silently installs ekko-os rules as another project's law. The build reads
    // content/rules, which has no local/ — this asserts that stays true even if
    // a stray local/ ever lands in dist.
    it('carries no rules/local, for any agent', async () => {
        const dist = fixtureDist()
        for (const agent of [
            'claude',
            'cursor',
            'opencode',
            'codex',
            'copilot',
            'zed',
        ] as const) {
            mkdirSync(join(dist, 'rules', agent, 'local'), { recursive: true })
            writeFileSync(
                join(dist, 'rules', agent, 'local', 'bun-lockfile.md'),
                'ekko only'
            )
        }
        for (const agent of [
            'claude',
            'cursor',
            'opencode',
            'codex',
            'copilot',
            'zed',
        ] as const) {
            const { tarGz, manifest } = await buildTarball({
                agent,
                distFrom: dist,
            })
            const paths = [...(await entries(tarGz)).keys()]
            expect(paths.filter((p) => p.includes('local/'))).toEqual([])
            expect(
                manifest.files.filter((f) => f.path.includes('local/'))
            ).toEqual([])
        }
    })

    it('manifest sha256 matches the gzip bytes', async () => {
        const dist = fixtureDist()
        const { tarGz, manifest } = await buildTarball({
            agent: 'claude',
            distFrom: dist,
        })
        const actual = createHash('sha256').update(tarGz).digest('hex')
        expect(manifest.sha256).toBe(actual)
    })

    it('output is deterministic: same input → same sha256', async () => {
        const dist = fixtureDist()
        const a = await buildTarball({ agent: 'claude', distFrom: dist })
        const b = await buildTarball({ agent: 'claude', distFrom: dist })
        expect(a.manifest.sha256).toBe(b.manifest.sha256)
    })

    it('throws on unknown agent', async () => {
        await expect(
            buildTarball({
                agent: 'bogus' as AtlasAgent,
                distFrom: fixtureDist(),
            })
        ).rejects.toThrow()
    })

    it('writes the manifest contract for opencode', async () => {
        const { tarGz } = await buildTarball({
            agent: 'opencode',
            distFrom: ecosystemDist(),
        })
        const contract = readFileSync(
            join(
                pkgRoot,
                'cli',
                'tests',
                'testdata',
                'contracts',
                'ecosystems.json'
            ),
            'utf8'
        )
        expect((await entries(tarGz)).get('ecosystems.json')).toBe(contract)
    })

    it('lists only payloads the agent ships', async () => {
        const dist = ecosystemDist()
        const listed = async (agent: AtlasAgent) => {
            const { tarGz } = await buildTarball({ agent, distFrom: dist })
            const tarEntries = await entries(tarGz)
            const paths = listedPaths(tarEntries.get('ecosystems.json') ?? '')
            return { names: [...tarEntries.keys()], paths }
        }

        const claude = await listed('claude')
        expect(claude.paths).toContain('skills/nextjs')
        expect(claude.paths.some((p) => p.startsWith('commands/'))).toBe(false)

        const copilot = await listed('copilot')
        expect(copilot.paths).toContain(
            'rules/typescript-style.instructions.md'
        )
        expect(copilot.paths.some((p) => p.startsWith('skills/'))).toBe(false)

        for (const agent of ATLAS_AGENTS) {
            const { names, paths } = await listed(agent)
            for (const path of paths) {
                expect(
                    names.some((name) => entryCoversPath(name, path)),
                    `${agent}: ${path}`
                ).toBe(true)
            }
        }
    })

    it('fails naming the agent and path when a listed path has no file', async () => {
        const dist = ecosystemDist()
        const e = emptyByEcosystem
        writeFileSync(
            join(dist, 'ecosystems.json'),
            JSON.stringify({
                rules: {
                    claude: e(),
                    cursor: e(),
                    opencode: e(),
                    codex: e(),
                    copilot: e(),
                    zed: { ...e(), go: ['rules/golang/style.md'] },
                },
                skills: e(),
            })
        )
        await expect(
            buildTarball({ agent: 'zed', distFrom: dist })
        ).rejects.toThrow(/zed.*rules\/rules\/golang\/style\.md/)
    })

    it('fails without dist/ecosystems.json', async () => {
        const dist = fixtureDist()
        rmSync(join(dist, 'ecosystems.json'))
        await expect(
            buildTarball({ agent: 'claude', distFrom: dist })
        ).rejects.toThrow(/ecosystems\.json/)
    })
})
