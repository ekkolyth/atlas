import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'
import { makeTempRepo } from './test-utils'

const guard = join(
    contentRoot,
    'skills',
    'dev-stack',
    'scripts',
    'dev-stack-guard.sh'
)
const staleHashMessage =
    'dev-stack: .agents/atlas/tools/dev-stack.md changed since /dev-stack installed it; rerun /dev-stack to run it from session hooks'
const blockMessage =
    "Use the repo's dev-stack commands in .agents/atlas/tools/dev-stack.md instead of starting services directly."

const entry = `---
domain: dev-stack
approved: docker compose
up: bun run stack:up
down: "bun run stack:down"
status: bun run stack:status   # prints KEY=value
reap: bun run stack:reap
---
`

function repoWithEntry(body = entry): string {
    const root = makeTempRepo('dev-stack-')
    mkdirSync(join(root, '.agents/atlas/tools'), { recursive: true })
    writeFileSync(join(root, '.agents/atlas/tools/dev-stack.md'), body)
    return root
}

function recordHash(root: string): void {
    const hooks = join(root, '.agents/hooks')
    mkdirSync(hooks, { recursive: true })
    const entryText = readFileSync(
        join(root, '.agents/atlas/tools/dev-stack.md'),
        'utf8'
    )
    writeFileSync(
        join(hooks, 'dev-stack.sha256'),
        `${createHash('sha256').update(entryText).digest('hex')}\n`
    )
}

function repoWithTrustedEntry(body = entry): string {
    const root = repoWithEntry(body)
    recordHash(root)
    return root
}

function rmHash(root: string): void {
    rmSync(join(root, '.agents/hooks/dev-stack.sha256'), { force: true })
}

async function waitForFile(path: string): Promise<boolean> {
    const deadline = Date.now() + 20_000
    while (Date.now() < deadline) {
        if (existsSync(path)) return true
        await new Promise((resolve) => setTimeout(resolve, 100))
    }
    return false
}

const env = (extra: Record<string, string> = {}) => {
    const { CLAUDE_PROJECT_DIR: _, ...rest } = process.env
    return { ...rest, ...extra }
}

function viaStdin(root: string, command: string) {
    return spawnSync(guard, [], {
        cwd: root,
        env: env(),
        encoding: 'utf8',
        input: JSON.stringify({ tool_name: 'Bash', tool_input: { command } }),
    })
}

function viaArgument(root: string, command: string) {
    return spawnSync(guard, [command], {
        cwd: root,
        env: env(),
        encoding: 'utf8',
    })
}

const blocked = [
    'bun dev',
    'bun run dev',
    'npm run dev',
    'pnpm dev',
    'pnpm run dev',
    'yarn dev',
    'docker compose up -d',
    'docker-compose up',
    'docker run --rm postgres',
    'migrate up',
    'goose up',
    'drizzle-kit migrate',
    'prisma migrate dev',
    'bun run migrate',
    'npm run migrate',
    'docker compose -f docker/compose.dev.yml up -d --wait',
    'docker compose --profile x up',
    'docker-compose -f x.yml up',
    'docker --context x run nginx',
    'bun run --filter web dev',
    'bun --filter web dev',
    'pnpm --filter web dev',
    'npm run -w web dev',
    'bun run --filter api migrate',
    'npm run --silent migrate',
    'npx prisma migrate dev',
    'bunx drizzle-kit migrate',
    'pnpm exec prisma migrate deploy',
    'pnpm dlx drizzle-kit migrate',
    'npx -y goose up',
    'bunx migrate up',
]

describe.each([
    ['stdin JSON', viaStdin],
    ['argument', viaArgument],
])('dev-stack guard (%s)', (_form, run) => {
    it.each([
        'bun run stack:up',
        'bun run stack:down',
        'bun run stack:status',
        'bun run stack:reap',
    ])('allows the mapped command %s', (command) => {
        expect(run(repoWithEntry(), command).status).toBe(0)
    })

    it.each(blocked)('blocks %s', (command) => {
        const result = run(repoWithEntry(), command)
        expect(result.status).toBe(2)
        expect(result.stderr.trim()).toBe(blockMessage)
    })

    it.each(
        ['&&', '||', ';', '|'].flatMap((separator) =>
            blocked.map((command) => [separator, command])
        )
    )('blocks after %s: %s', (separator, command) => {
        expect(
            run(repoWithEntry(), `cd app ${separator} ${command}`).status
        ).toBe(2)
    })

    it.each([
        '.agents/hooks/dev-stack-guard.sh --run up',
        "'.agents/hooks/dev-stack-guard.sh' --run up",
        '.agents/hooks/dev-stack-guard.sh "--run" up',
    ])('blocks agents from calling --run: %s', (command) => {
        const result = run(repoWithEntry(), command)
        expect(result.status).toBe(2)
        expect(result.stderr).toContain('--run is for session hooks only.')
    })

    it.each([
        'bash .agents/hooks/dev-stack-guard.sh --run reap',
        'FOO=1 .agents/hooks/dev-stack-guard.sh --run down --detach',
        'cd app && .agents/hooks/dev-stack-guard.sh --run up',
    ])('blocks --run calls through a wrapper or prefix: %s', (command) => {
        expect(run(repoWithEntry(), command).status).toBe(2)
    })

    it.each([
        "echo '<<'\nbun dev",
        "git commit -m \"fix the user's form\" && bun dev && echo 'started'",
        "echo \"don't\" ; docker compose up -d ; echo 'ok'",
        'git commit -m "line one\n\nline two" && bun dev',
        'echo "a\nb"\nbun dev',
        'cat <<EOF\nbody\nEOF\nbun dev',
    ])('blocks a real segment after tricky quoting: %s', (command) => {
        expect(run(repoWithEntry(), command).status).toBe(2)
    })

    it('allows cd <repo root> && <mapped> in quoted and unquoted form', () => {
        const root = repoWithEntry(
            entry.replace('bun run stack:up', 'docker compose up -d --wait')
        )
        for (const form of [
            `cd ${root} && docker compose up -d --wait`,
            `cd "${root}" && docker compose up -d --wait`,
            `cd '${root}' && docker compose up -d --wait`,
        ]) {
            expect(run(root, form).status).toBe(0)
        }
    })

    it('blocks cd to another directory before a mapped command that matches a pattern', () => {
        const root = repoWithEntry(
            entry.replace('bun run stack:up', 'docker compose up -d --wait')
        )
        expect(run(root, 'cd /tmp && docker compose up -d --wait').status).toBe(
            2
        )
        expect(
            run(root, `cd ${root} && docker compose up -d --wait --build`)
                .status
        ).toBe(2)
    })

    it('does not allow a body line to act as a mapped command', () => {
        const root = repoWithEntry(`${entry}\nup: bun dev\n`)
        expect(run(root, 'bun dev').status).toBe(2)
    })

    it('blocks a pattern inside a subshell', () => {
        expect(run(repoWithEntry(), '(cd app && bun dev)').status).toBe(2)
    })

    it('blocks a pattern behind an inline env assignment', () => {
        expect(
            run(repoWithEntry(), 'DATABASE_URL=postgres://x PORT=1 bun dev')
                .status
        ).toBe(2)
    })

    it.each([
        'grep migrate src',
        'cat docker-compose.yml',
        'git log',
        'bun run test',
        'git commit -m "fix; migrate users"',
        "echo 'a | bun dev'",
        "git commit -F - <<'MSG'\nadd column\n\nmigrate old rows in a later change\nMSG",
        'docker compose logs',
        'docker compose -f x.yml ps',
        'bun run build',
        'bun run --filter web test',
        'docker ps',
        'npx tsc --noEmit',
        "grep -rn 'dev-stack-guard.sh --run' packages/",
        'git commit -m "call dev-stack-guard.sh --run reap"',
        '.agents/hooks/dev-stack-guard.sh --hash',
        'git commit -m "subject\n\nmigrate old rows later"',
        "git commit -m \"it's fine\" && echo 'done'",
    ])('allows the unrelated command %s', (command) => {
        expect(run(repoWithEntry(), command).status).toBe(0)
    })

    it.each(
        blocked
    )('still blocks %s when the repo has no entry', (command) => {
        expect(run(makeTempRepo('dev-stack-'), command).status).toBe(2)
    })
})

describe('dev-stack guard environment', () => {
    it('reads the entry from CLAUDE_PROJECT_DIR when set', () => {
        const root = repoWithEntry()
        const elsewhere = makeTempRepo('dev-stack-')
        const result = spawnSync(guard, ['bun run stack:up'], {
            cwd: elsewhere,
            env: env({ CLAUDE_PROJECT_DIR: root }),
            encoding: 'utf8',
        })
        expect(result.status).toBe(0)
    })

    it('exits 1 in stdin form when jq is missing', () => {
        const bin = mkdtempSync(join(tmpdir(), 'dev-stack-bin-'))
        for (const tool of [
            'bash',
            'git',
            'grep',
            'sed',
            'awk',
            'cat',
            'nohup',
            'dirname',
        ]) {
            const found = spawnSync('bash', ['-c', `command -v ${tool}`], {
                encoding: 'utf8',
            }).stdout.trim()
            if (found) symlinkSync(found, join(bin, tool))
        }
        const result = spawnSync(guard, [], {
            cwd: repoWithEntry(),
            env: env({ PATH: bin }),
            encoding: 'utf8',
            input: JSON.stringify({ tool_input: { command: 'bun dev' } }),
        })
        expect(result.status).toBe(1)
        expect(result.stderr).toContain('jq is not installed')
    })
})

describe('dev-stack guard --hash', () => {
    it('prints the sha256 hex of the entry', () => {
        const root = repoWithEntry()
        const result = spawnSync(guard, ['--hash'], {
            cwd: root,
            env: env(),
            encoding: 'utf8',
        })
        expect(result.status).toBe(0)
        expect(result.stdout.trim()).toBe(
            createHash('sha256').update(entry).digest('hex')
        )
    })

    it('prints nothing and exits 0 when the entry is missing', () => {
        const result = spawnSync(guard, ['--hash'], {
            cwd: makeTempRepo('dev-stack-'),
            env: env(),
            encoding: 'utf8',
        })
        expect(result.status).toBe(0)
        expect(result.stdout).toBe('')
    })
})

describe('dev-stack guard --run', () => {
    const runOperation = (root: string, ...args: string[]) =>
        spawnSync(guard, ['--run', ...args], {
            cwd: root,
            env: env(),
            encoding: 'utf8',
        })

    it('runs the mapped command from the repo root', () => {
        const root = repoWithTrustedEntry(
            entry.replace('bun run stack:reap', 'echo reaped > reap.out')
        )
        const result = spawnSync(guard, ['--run', 'reap'], {
            cwd: join(root, '.agents'),
            env: env(),
            encoding: 'utf8',
        })
        expect(result.status).toBe(0)
        expect(readFileSync(join(root, 'reap.out'), 'utf8').trim()).toBe(
            'reaped'
        )
    })

    it('does nothing when the operation is not mapped', () => {
        const root = repoWithTrustedEntry(entry.replace(/^reap:.*\n/m, ''))
        expect(runOperation(root, 'reap').status).toBe(0)
    })

    it('does nothing when the repo has no entry', () => {
        expect(runOperation(makeTempRepo('dev-stack-'), 'down').status).toBe(0)
    })

    it('runs only up, down, status and reap', () => {
        const root = repoWithTrustedEntry(
            entry.replace(
                'approved: docker compose',
                'approved: touch approved.out'
            )
        )
        expect(runOperation(root, 'approved').status).toBe(0)
        expect(existsSync(join(root, 'approved.out'))).toBe(false)
    })

    it('reads operation keys from the frontmatter only', () => {
        const root = repoWithTrustedEntry(
            `${entry.replace(/^reap:.*\n/m, '')}\nreap: touch body.out\n`
        )
        expect(runOperation(root, 'reap').status).toBe(0)
        expect(existsSync(join(root, 'body.out'))).toBe(false)
    })

    it.each([
        ['missing', (root: string) => rmHash(root)],
        [
            'stale',
            (root: string) =>
                writeFileSync(
                    join(root, '.agents/hooks/dev-stack.sha256'),
                    `${'0'.repeat(64)}\n`
                ),
        ],
    ])('skips with a notice when the recorded hash is %s', (_name, spoil) => {
        const root = repoWithTrustedEntry(
            entry.replace('bun run stack:reap', 'touch reap.out')
        )
        spoil(root)
        const result = runOperation(root, 'reap')
        expect(result.status).toBe(0)
        expect(result.stderr.trim()).toBe(staleHashMessage)
        expect(existsSync(join(root, 'reap.out'))).toBe(false)
    })

    it('skips --detach runs when the entry changed after the hash was recorded', () => {
        const root = repoWithTrustedEntry(
            entry.replace('"bun run stack:down"', '"touch down.out"')
        )
        appendFileSync(join(root, '.agents/atlas/tools/dev-stack.md'), 'edit\n')
        const result = runOperation(root, 'down', '--detach')
        expect(result.status).toBe(0)
        expect(result.stderr.trim()).toBe(staleHashMessage)
        expect(existsSync(join(root, 'down.out'))).toBe(false)
    })

    it('gives the mapped command an empty stdin', () => {
        const root = repoWithTrustedEntry(
            entry.replace('bun run stack:reap', 'cat > stdin.out')
        )
        const result = spawnSync(guard, ['--run', 'reap'], {
            cwd: root,
            env: env(),
            input: 'hook payload',
        })
        expect(result.status).toBe(0)
        expect(readFileSync(join(root, 'stdin.out'), 'utf8')).toBe('')
    })

    it('gives a --detach command an empty stdin', async () => {
        const root = repoWithTrustedEntry(
            entry.replace(
                '"bun run stack:down"',
                '"cat > stdin.out; touch done.out"'
            )
        )
        const result = spawnSync(guard, ['--run', 'down', '--detach'], {
            cwd: root,
            env: env(),
            input: 'hook payload',
        })
        expect(result.status).toBe(0)
        expect(await waitForFile(join(root, 'done.out'))).toBe(true)
        expect(readFileSync(join(root, 'stdin.out'), 'utf8')).toBe('')
    })

    it('returns before a slow --detach command finishes and still runs it', async () => {
        const root = repoWithTrustedEntry(
            entry.replace('"bun run stack:down"', '"sleep 5 && touch down.out"')
        )
        const started = Date.now()
        const result = spawnSync(guard, ['--run', 'down', '--detach'], {
            cwd: root,
            env: env(),
        })
        expect(result.status).toBe(0)
        expect(Date.now() - started).toBeLessThan(4000)
        expect(existsSync(join(root, 'down.out'))).toBe(false)
        expect(await waitForFile(join(root, 'down.out'))).toBe(true)
    })
})
