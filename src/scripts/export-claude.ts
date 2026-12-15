import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import { join, relative, resolve, sep } from 'node:path'
import { promisify } from 'node:util'
import { gzip } from 'node:zlib'
import { pack } from 'tar-stream'
import { pkgRoot } from '../paths'

const gzipAsync = promisify(gzip)

// `.claude/` holds generated rules, skills, agents, hooks, and settings. Only
// the first three belong in an export. The local rules mirror is excluded;
// its source and the atlas live in the shared `.agents/` home.
const KINDS = ['rules', 'skills', 'agents'] as const

// The repo's own layer, living inside a shipped kind. The setup tarball never
// carries it (see tarball.ts) and neither may this — a bundle that ships it
// hands the authoring repo's local rules to whatever repo unpacks it, where
// they outrank the shipped layer on conflict.
const LOCAL = 'local'

interface Entry {
    body: Buffer
    mode: number
    path: string
}

function collect(
    kind: string,
    kindRoot: string,
    dir: string,
    out: Entry[]
): void {
    for (const name of readdirSync(dir)) {
        if (name === '.DS_Store') continue
        const abs = join(dir, name)
        const rel = relative(kindRoot, abs)
        if (kind === 'rules' && (rel === LOCAL || rel.startsWith(LOCAL + sep)))
            continue
        // statSync follows symlinks, so an export stays portable even where
        // .claude/ still points into the gitignored dist/. A dangling link
        // throws here, which is the right outcome — exporting a broken tree
        // silently would just move the problem.
        let info: ReturnType<typeof statSync>
        try {
            info = statSync(abs)
        } catch {
            console.warn(`  skipped (dangling link): ${kind}/${rel}`)
            continue
        }
        if (info.isDirectory()) {
            collect(kind, kindRoot, abs, out)
            continue
        }
        out.push({
            body: readFileSync(abs),
            mode: info.mode & 0o777,
            path: `.claude/${kind}/${rel}`,
        })
    }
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
    for (const entry of entries) {
        await new Promise<void>((res, rej) => {
            tar.entry(
                {
                    gid: 0,
                    gname: '',
                    mode: entry.mode,
                    mtime: new Date(0),
                    name: entry.path,
                    size: entry.body.byteLength,
                    type: 'file',
                    uid: 0,
                    uname: '',
                },
                entry.body,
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

export async function exportClaude(
    claudeRoot: string,
    outFile: string
): Promise<{ bytes: number; fileCount: number; sha256: string }> {
    const entries: Entry[] = []
    for (const kind of KINDS) {
        const kindRoot = join(claudeRoot, kind)
        try {
            if (!statSync(kindRoot).isDirectory()) continue
        } catch {
            continue
        }
        collect(kind, kindRoot, kindRoot, entries)
    }
    entries.sort((a, b) => a.path.localeCompare(b.path))
    const tarGz = await gzipAsync(await packEntries(entries), { level: 9 })
    writeFileSync(outFile, tarGz)
    return {
        bytes: tarGz.byteLength,
        fileCount: entries.length,
        sha256: createHash('sha256').update(tarGz).digest('hex'),
    }
}

function parseArgs(argv: string[]): { out?: string } {
    const out: { out?: string } = {}
    for (let i = 0; i < argv.length; i++) {
        if (argv[i] === '--out') out.out = argv[++i]
    }
    return out
}

async function main(): Promise<void> {
    const args = parseArgs(process.argv.slice(2))
    const repoRoot = resolve(pkgRoot, '..', '..')
    const claudeRoot = join(repoRoot, '.claude')
    const outFile = resolve(args.out ?? join(repoRoot, 'claude-export.tar.gz'))

    try {
        statSync(claudeRoot)
    } catch {
        console.error(`export-claude: no .claude/ at ${claudeRoot}`)
        process.exit(1)
    }

    const result = await exportClaude(claudeRoot, outFile)
    console.log(`export-claude: ${outFile}`)
    console.log(
        `  ${result.fileCount} files, ${(result.bytes / 1e6).toFixed(1)} MB, sha256 ${result.sha256.slice(0, 12)}`
    )
    console.log(`  included: ${KINDS.join(', ')} (minus rules/${LOCAL})`)
    console.log(
        `  unpack on the far side with: tar -xzf ${outFile.split('/').pop()}`
    )
}

if (import.meta.main) await main()
