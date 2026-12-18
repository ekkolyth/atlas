import { createHash } from 'node:crypto'
import {
    mkdirSync,
    readdirSync,
    readFileSync,
    statSync,
    writeFileSync,
} from 'node:fs'
import { join, relative, sep } from 'node:path'
import { promisify } from 'node:util'
import { gzip } from 'node:zlib'
import { pack } from 'tar-stream'
import { ECOSYSTEMS, parseBuildEcosystems } from './lib/ecosystems'
import { distRoot } from './paths'

const gzipAsync = promisify(gzip)

export type AtlasAgent =
    | 'claude'
    | 'cursor'
    | 'opencode'
    | 'codex'
    | 'copilot'
    | 'zed'
export const ATLAS_AGENTS: AtlasAgent[] = [
    'claude',
    'cursor',
    'opencode',
    'codex',
    'copilot',
    'zed',
]

export interface TarballManifest {
    agent: AtlasAgent
    builtAt: string
    fileCount: number
    files: { path: string; sha256: string }[]
    sha256: string
    totalBytes: number
}

interface Entry {
    body: Buffer
    mode?: number
    path: string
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

// `local` is reserved in every emitted rules layout: it's the consuming repo's
// own layer, and it outranks the shipped one on conflict. A tarball carrying
// the authoring repo's copy therefore installs ekko-os's rules as some other
// project's law. The build reads content/rules, which has no local/ — this is
// the structural guarantee behind that, so a stray one in dist can't ship.
function isLocalLayer(rel: string): boolean {
    return rel.split(sep).includes('local')
}

// Per-agent rules emitted under dist/rules/<agent>/..., packed at
// rules/<relative path> in the tarball.
function collectRules(distFrom: string, agent: AtlasAgent): Entry[] {
    const root = join(distFrom, 'rules', agent)
    try {
        statSync(root)
    } catch {
        return []
    }
    return listFilesUnder(root)
        .filter((abs) => !isLocalLayer(relative(root, abs)))
        .map((abs) => ({
            body: readFileSync(abs),
            path: `rules/${relative(root, abs)}`,
        }))
}

// Skills emitted flat under dist/skills/<skill>/...
function collectSkills(distFrom: string): Entry[] {
    const root = join(distFrom, 'skills')
    try {
        statSync(root)
    } catch {
        return []
    }
    return listFilesUnder(root).map((abs) => ({
        body: readFileSync(abs),
        mode: statSync(abs).mode & 0o777,
        path: `skills/${relative(root, abs)}`,
    }))
}

function collectAgents(distFrom: string, agent: AtlasAgent): Entry[] {
    // Codex CLI takes TOML sub-agents, installed to .codex/agents/;
    // opencode needs its own MD shape (hex colours, no scalar `tools`,
    // non-agents stripped) or it refuses to start; claude takes the
    // Claude-shape MD as-is. The payload path is `agents/` for every agent —
    // the CLI installer names the destination.
    const subdir =
        agent === 'codex'
            ? 'agents-codex'
            : agent === 'opencode'
              ? 'agents-opencode'
              : 'agents'
    const root = join(distFrom, subdir)
    try {
        statSync(root)
    } catch {
        return []
    }
    return listFilesUnder(root).map((abs) => ({
        body: readFileSync(abs),
        path: `agents/${relative(root, abs)}`,
    }))
}

// opencode's `/name` palette wrappers, one per shipped skill, read from
// dist/commands-opencode/ (see build.ts).
function collectCommands(distFrom: string, agent: AtlasAgent): Entry[] {
    if (agent !== 'opencode') return []
    const root = join(distFrom, 'commands-opencode')
    try {
        statSync(root)
    } catch {
        return []
    }
    return listFilesUnder(root).map((abs) => ({
        body: readFileSync(abs),
        path: `commands/${relative(root, abs)}`,
    }))
}

function collectConfig(distFrom: string, agent: AtlasAgent): Entry[] {
    if (agent !== 'opencode') return []
    const file = join(distFrom, 'config', 'opencode.json')
    try {
        return statSync(file).isFile()
            ? [{ body: readFileSync(file), path: 'config/opencode.json' }]
            : []
    } catch {
        return []
    }
}

// Cursor reads SKILL.md natively out of .cursor/skills/, so it takes the
// skills payload — but not the sub-agents one: it discovers those from flat
// .md files in .cursor/agents/ under its own frontmatter dialect, and the
// nested Claude-shape tree we emit is not that shape. Zed is excluded for a
// blunter reason: Zed Agent has no sub-agent surface at all.
function shipsSkills(agent: AtlasAgent): boolean {
    return (
        agent === 'claude' ||
        agent === 'zed' ||
        agent === 'opencode' ||
        agent === 'codex' ||
        agent === 'cursor'
    )
}

export function entryCoversPath(entryName: string, path: string): boolean {
    return entryName === path || entryName.startsWith(`${path}/`)
}

// dist/ecosystems.json lists payload paths per ecosystem for every agent. The
// tarball keeps only what this agent ships, as paths relative to the tarball
// root, so the installer can skip an ecosystem's files. A listed path with no
// payload entry fails the build, since the installer would reject the stage.
function collectEcosystemManifest(
    distFrom: string,
    agent: AtlasAgent,
    payload: Entry[]
): Entry {
    const membership = parseBuildEcosystems(
        JSON.parse(readFileSync(join(distFrom, 'ecosystems.json'), 'utf8'))
    )
    const ecosystems: Record<string, string[]> = {}
    for (const key of ECOSYSTEMS) {
        const paths = membership.rules[agent][key].map((p) => `rules/${p}`)
        if (shipsSkills(agent)) {
            paths.push(...membership.skills[key].map((n) => `skills/${n}`))
        }
        if (agent === 'opencode') {
            paths.push(...membership.skills[key].map((n) => `commands/${n}.md`))
        }
        for (const path of paths) {
            if (!payload.some((entry) => entryCoversPath(entry.path, path))) {
                throw new Error(
                    `${agent}: ecosystems.json lists ${path}, which is not in the tarball`
                )
            }
        }
        ecosystems[key] = paths.sort((a, b) => a.localeCompare(b))
    }
    return {
        body: Buffer.from(`${JSON.stringify({ ecosystems }, null, 2)}\n`),
        path: 'ecosystems.json',
    }
}

function collectEntries(distFrom: string, agent: AtlasAgent): Entry[] {
    const wantsSkills = shipsSkills(agent)
    const wantsAgents = wantsSkills && agent !== 'cursor' && agent !== 'zed'
    const payload = [
        ...collectRules(distFrom, agent),
        ...(wantsSkills ? collectSkills(distFrom) : []),
        ...(wantsAgents ? collectAgents(distFrom, agent) : []),
        ...collectCommands(distFrom, agent),
        ...collectConfig(distFrom, agent),
    ]
    const out = [...payload, collectEcosystemManifest(distFrom, agent, payload)]
    out.sort((a, b) => a.path.localeCompare(b.path))
    return out
}

async function packEntries(entries: Entry[]): Promise<Buffer> {
    const tar = pack()
    const chunks: Uint8Array[] = []
    // streamx types the payload as unknown; tar-stream only ever emits bytes
    tar.on('data', (c) => {
        if (!(c instanceof Uint8Array)) {
            throw new TypeError('tar stream emitted a non-binary chunk')
        }
        chunks.push(c)
    })
    for (const e of entries) {
        await new Promise<void>((res, rej) => {
            tar.entry(
                {
                    gid: 0,
                    gname: '',
                    mode: e.mode ?? 0o644,
                    mtime: new Date(0),
                    name: e.path,
                    size: e.body.byteLength,
                    type: 'file',
                    uid: 0,
                    uname: '',
                },
                e.body,
                (err) => (err ? rej(err) : res())
            )
        })
    }
    await new Promise<void>((res) => {
        tar.on('end', () => res())
        tar.finalize()
    })
    return Buffer.concat(chunks)
}

export async function buildTarball({
    agent,
    distFrom,
}: {
    agent: AtlasAgent
    // Built dist root (contains rules/<agent>/, skills/<skill>/, agents/).
    distFrom: string
}): Promise<{ manifest: TarballManifest; tarGz: Buffer }> {
    if (!ATLAS_AGENTS.includes(agent))
        throw new Error(`unknown agent: ${agent}`)
    const entries = collectEntries(distFrom, agent)
    const tarBytes = await packEntries(entries)
    const tarGz = await gzipAsync(tarBytes, { level: 9 })
    const sha256 = createHash('sha256').update(tarGz).digest('hex')
    const files = entries.map((e) => ({
        path: e.path,
        sha256: createHash('sha256').update(e.body).digest('hex'),
    }))
    return {
        manifest: {
            agent,
            builtAt: '1970-01-01T00:00:00Z',
            fileCount: entries.length,
            files,
            sha256,
            totalBytes: tarGz.byteLength,
        },
        tarGz,
    }
}

function parseArgs(argv: string[]): Record<string, string | undefined> {
    const out: Record<string, string | undefined> = {}
    for (let i = 0; i < argv.length; i++) {
        const a = argv[i]
        if (a?.startsWith('--')) out[a.slice(2)] = argv[++i]
    }
    return out
}

async function main() {
    const args = parseArgs(process.argv.slice(2))
    const outDir = args.out
    if (!outDir) throw new Error('--out <dir> required')
    const distFrom = args.dist ?? distRoot
    const agents = (args.agents?.split(',') ?? ATLAS_AGENTS) as AtlasAgent[]
    mkdirSync(outDir, { recursive: true })
    for (const agent of agents) {
        const { tarGz, manifest } = await buildTarball({ agent, distFrom })
        const tarPath = join(outDir, `${agent}.tar.gz`)
        const manifestPath = join(outDir, `${agent}.manifest.json`)
        writeFileSync(tarPath, tarGz)
        writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`)
        console.log(
            `[tarball] ${agent}: ${manifest.fileCount} files, ${manifest.totalBytes}B, sha256=${manifest.sha256.slice(0, 12)}`
        )
    }
}

if (import.meta.main) {
    void main().catch((err) => {
        console.error(err)
        process.exit(1)
    })
}
