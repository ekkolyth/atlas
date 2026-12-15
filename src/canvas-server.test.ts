import { type ChildProcess, execFileSync, spawn } from 'node:child_process'
import {
    cpSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from 'node:fs'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'
import { makeTempRepo } from './test-utils'

const scripts = join(contentRoot, 'skills', 'canvas', 'scripts')
const startScript = join(scripts, 'start-server.sh')
const runName = '2026-11-25-test'

async function freePort(): Promise<number> {
    return new Promise((resolve) => {
        const server = createServer()
        server.listen(0, '127.0.0.1', () => {
            const { port } = server.address() as { port: number }
            server.close(() => resolve(port))
        })
    })
}

function makeRoot(): string {
    return makeTempRepo('canvas-')
}

function startForeground(
    root: string,
    port?: number,
    script = startScript
): { child: ChildProcess; info: Promise<Record<string, unknown>> } {
    const env = { ...process.env }
    delete env.CANVAS_PORT
    if (port !== undefined) env.CANVAS_PORT = String(port)
    const child = spawn(
        script,
        [
            '--project-dir',
            root,
            '--skill',
            'dream',
            '--run',
            runName,
            '--foreground',
        ],
        { env }
    )
    const info = new Promise<Record<string, unknown>>((resolve, reject) => {
        child.stdout?.on('data', (chunk: Buffer) => {
            const line = chunk
                .toString()
                .split('\n')
                .find((text) => text.includes('server-started'))
            if (line) resolve(JSON.parse(line))
        })
        child.on('exit', (code) => reject(new Error(`exited ${code}`)))
    })
    return { child, info }
}

function stopServer(child: ChildProcess, sessionDir: string): Promise<unknown> {
    const exited = new Promise((resolve) => child.on('exit', resolve))
    execFileSync(join(scripts, 'stop-server.sh'), [sessionDir])
    return exited
}

describe('canvas server', () => {
    it('serves keyed screens, a keyless picker, and stops cleanly', async () => {
        const root = makeRoot()
        const port = await freePort()
        const { child, info: infoPromise } = startForeground(root, port)
        try {
            const info = await infoPromise

            expect(Object.keys(info).sort()).toEqual(
                [
                    'host',
                    'idle_timeout_ms',
                    'port',
                    'screen_dir',
                    'state_dir',
                    'type',
                    'url',
                    'url_host',
                ].sort()
            )
            expect(info.screen_dir).toBe(
                join(root, `.agents/logs/dream/${runName}/canvas/content`)
            )

            const base = `http://127.0.0.1:${port}`
            expect((await fetch(`${base}/`)).status).toBe(403)
            const key = new URL(info.url as string).searchParams.get('key')
            expect((await fetch(`${base}/?key=${key}`)).status).toBe(200)
            const picker = await fetch(`${base}/picker.js`)
            expect(picker.status).toBe(200)
            expect(picker.headers.get('content-type')).toContain('javascript')
            expect(picker.headers.get('cross-origin-resource-policy')).toBe(
                'cross-origin'
            )
            expect(picker.headers.get('set-cookie')).toBeNull()

            for (const name of ['last-port', 'last-token']) {
                const file = join(root, '.agents/state/canvas', name)
                expect(existsSync(file)).toBe(true)
                expect(statSync(file).mode & 0o777).toBe(0o600)
            }

            await stopServer(child, dirname(info.state_dir as string))
            expect(
                existsSync(join(info.state_dir as string, 'server-stopped'))
            ).toBe(true)
            expect(
                readFileSync(
                    join(info.state_dir as string, 'server-stopped'),
                    'utf8'
                )
            ).toContain('"reason"')
        } finally {
            child.kill()
        }
    }, 20_000)

    it('starts again in the same run folder after a stop', async () => {
        const root = makeRoot()
        const port = await freePort()
        const first = startForeground(root, port)
        let second: ReturnType<typeof startForeground> | undefined
        try {
            const firstInfo = await first.info
            const sessionDir = dirname(firstInfo.state_dir as string)
            await stopServer(first.child, sessionDir)

            second = startForeground(root, port)
            const secondInfo = await second.info
            const stateDir = secondInfo.state_dir as string
            expect(existsSync(join(stateDir, 'server-info'))).toBe(true)
            expect(existsSync(join(stateDir, 'server-stopped'))).toBe(false)
            expect(existsSync(join(stateDir, 'events'))).toBe(false)

            await stopServer(second.child, sessionDir)
        } finally {
            first.child.kill()
            second?.child.kill()
        }
    }, 30_000)

    it('leaves an unrelated process alone when the pid file is stale', async () => {
        const root = makeRoot()
        const port = await freePort()
        const stateDir = join(
            root,
            `.agents/logs/dream/${runName}/canvas/state`
        )
        mkdirSync(stateDir, { recursive: true })
        const bystander = spawn('sleep', ['60'])
        writeFileSync(join(stateDir, 'server.pid'), `${bystander.pid}\n`)
        writeFileSync(
            join(stateDir, 'server-instance-id'),
            `${'ab'.repeat(16)}\n`
        )
        const started = startForeground(root, port)
        try {
            const info = await started.info
            expect(bystander.exitCode).toBeNull()
            expect(bystander.signalCode).toBeNull()
            await stopServer(started.child, dirname(info.state_dir as string))
        } finally {
            bystander.kill()
            started.child.kill()
        }
    }, 20_000)

    it('stops the running server and reuses its port when started again without a stop', async () => {
        const root = makeRoot()
        const first = startForeground(root)
        let second: ReturnType<typeof startForeground> | undefined
        try {
            const firstInfo = await first.info
            const firstExited = new Promise((resolve) =>
                first.child.on('exit', resolve)
            )
            const firstPid = readFileSync(
                join(firstInfo.state_dir as string, 'server.pid'),
                'utf8'
            ).trim()

            second = startForeground(root)
            const secondInfo = await second.info
            await firstExited

            expect(secondInfo.port).toBe(firstInfo.port)
            expect(
                readFileSync(
                    join(secondInfo.state_dir as string, 'server.pid'),
                    'utf8'
                ).trim()
            ).not.toBe(firstPid)

            await stopServer(
                second.child,
                dirname(secondInfo.state_dir as string)
            )
        } finally {
            first.child.kill()
            second?.child.kill()
        }
    }, 30_000)

    it('refuses to start over a server that did not stop', () => {
        const root = makeRoot()
        const skillsCopy = realpathSync(
            mkdtempSync(join(tmpdir(), 'canvas-skills-'))
        )
        try {
            for (const name of ['canvas', 'atlas-log']) {
                cpSync(
                    join(contentRoot, 'skills', name),
                    join(skillsCopy, name),
                    { recursive: true }
                )
            }
            const stubStop = join(skillsCopy, 'canvas/scripts/stop-server.sh')
            writeFileSync(
                stubStop,
                '#!/usr/bin/env bash\necho \'{"status": "failed"}\'\nexit 1\n',
                { mode: 0o755 }
            )

            const stateDir = join(
                root,
                `.agents/logs/dream/${runName}/canvas/state`
            )
            mkdirSync(stateDir, { recursive: true })
            const markers = {
                'server.pid': '424242\n',
                'server-instance-id': `${'cd'.repeat(16)}\n`,
                'server-info': '{"old":true}\n',
                events: '{"event":"old"}\n',
            }
            for (const [name, text] of Object.entries(markers)) {
                writeFileSync(join(stateDir, name), text)
            }

            let stdout = ''
            let status: number | null = 0
            try {
                execFileSync(
                    join(skillsCopy, 'canvas/scripts/start-server.sh'),
                    [
                        '--project-dir',
                        root,
                        '--skill',
                        'dream',
                        '--run',
                        runName,
                        '--foreground',
                    ],
                    { stdio: 'pipe', timeout: 10_000 }
                )
            } catch (error) {
                const failure = error as {
                    stdout: Buffer
                    status: number | null
                }
                stdout = String(failure.stdout)
                status = failure.status
            }

            expect(status).toBe(1)
            expect(stdout).toContain('424242')
            for (const [name, text] of Object.entries(markers)) {
                expect(readFileSync(join(stateDir, name), 'utf8')).toBe(text)
            }
            expect(existsSync(join(stateDir, 'server-stopped'))).toBe(false)
        } finally {
            rmSync(skillsCopy, { recursive: true, force: true })
        }
    })

    it('refuses to start without --project-dir, --skill, and --run', () => {
        const root = makeRoot()
        const attempts = [
            ['--foreground'],
            ['--skill', 'dream', '--run', runName, '--foreground'],
            ['--project-dir', root, '--run', runName, '--foreground'],
            ['--project-dir', root, '--skill', 'dream', '--foreground'],
        ]
        for (const args of attempts) {
            let stdout = ''
            let status: number | null = 0
            try {
                execFileSync(startScript, args, {
                    stdio: 'pipe',
                    timeout: 5_000,
                })
            } catch (error) {
                const failure = error as {
                    stdout: Buffer
                    status: number | null
                }
                stdout = String(failure.stdout)
                status = failure.status
            }
            expect(status).toBe(1)
            expect(stdout).toContain('--project-dir, --skill, and --run')
        }
        expect(existsSync(join(root, '.agents'))).toBe(false)
    })

    it('refuses a project dir outside a git repo', () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), 'canvas-nogit-')))
        let stdout = ''
        let status: number | null = 0
        try {
            execFileSync(
                startScript,
                [
                    '--project-dir',
                    root,
                    '--skill',
                    'dream',
                    '--run',
                    runName,
                    '--foreground',
                ],
                { stdio: 'pipe', timeout: 5_000 }
            )
        } catch (error) {
            const failure = error as { stdout: Buffer; status: number | null }
            stdout = String(failure.stdout)
            status = failure.status
        } finally {
            const leftover = existsSync(join(root, '.agents'))
            rmSync(root, { recursive: true, force: true })
            expect(leftover).toBe(false)
        }
        expect(status).toBe(1)
        expect(stdout).toContain('not in a git repository')
    })

    it('keeps state files under the git root and leaves the session folder after stop', async () => {
        const root = makeRoot()
        const subdir = join(root, 'packages', 'app')
        mkdirSync(subdir, { recursive: true })
        const child = spawn(
            startScript,
            [
                '--project-dir',
                subdir,
                '--skill',
                'dream',
                '--run',
                runName,
                '--foreground',
            ],
            { env: { ...process.env, CANVAS_PORT: String(await freePort()) } }
        )
        const info = await new Promise<Record<string, unknown>>(
            (resolve, reject) => {
                child.stdout?.on('data', (chunk: Buffer) => {
                    const line = chunk
                        .toString()
                        .split('\n')
                        .find((text) => text.includes('server-started'))
                    if (line) resolve(JSON.parse(line))
                })
                child.on('exit', (code) => reject(new Error(`exited ${code}`)))
            }
        )
        try {
            const sessionDir = dirname(info.state_dir as string)
            expect(sessionDir.startsWith(`${root}/`)).toBe(true)
            expect(existsSync(join(subdir, '.agents/state'))).toBe(false)
            expect(
                existsSync(join(root, '.agents/state/canvas/last-token'))
            ).toBe(true)

            await stopServer(child, sessionDir)
            expect(existsSync(join(sessionDir, 'content'))).toBe(true)
        } finally {
            child.kill()
        }
    }, 20_000)

    it('requires CANVAS_DIR when the server is run directly', () => {
        let stderr = ''
        let status: number | null = 0
        const env = { ...process.env }
        delete env.CANVAS_DIR
        try {
            execFileSync('node', [join(scripts, 'server.js')], {
                env,
                stdio: 'pipe',
                timeout: 5_000,
            })
        } catch (error) {
            const failure = error as { stderr: Buffer; status: number | null }
            stderr = String(failure.stderr)
            status = failure.status
        }
        expect(status).toBe(1)
        expect(stderr).toContain('CANVAS_DIR')
    })

    it('inserts the theme before a closing head tag of any case', async () => {
        const root = makeRoot()
        const port = await freePort()
        const { child, info: infoPromise } = startForeground(root, port)
        try {
            const info = await infoPromise
            writeFileSync(
                join(info.screen_dir as string, 'page.html'),
                '<!doctype html><html><head><title>t</title></HEAD><body>hi</body></html>'
            )
            const key = new URL(info.url as string).searchParams.get('key')
            // `/?key=` answers with the bootstrap page; the screen itself is
            // served to a cookie-authenticated `/`
            const body = await (
                await fetch(`http://127.0.0.1:${port}/`, {
                    headers: { cookie: `canvas-key-${port}=${key}` },
                })
            ).text()

            const titleAt = body.indexOf('<title>t</title>')
            const styleAt = body.indexOf('<style>')
            const headCloseAt = body.search(/<\/head\s*>/i)
            expect(titleAt).toBeGreaterThanOrEqual(0)
            expect(styleAt).toBeGreaterThan(titleAt)
            expect(headCloseAt).toBeGreaterThan(styleAt)
            expect(body.slice(styleAt, headCloseAt)).toContain('--background:')

            await stopServer(child, dirname(info.state_dir as string))
        } finally {
            child.kill()
        }
    }, 20_000)

    it('errors instead of hanging when a value flag has no value', () => {
        let stdout = ''
        let status: number | null = 0
        try {
            execFileSync(startScript, ['--skill'], {
                stdio: 'pipe',
                timeout: 5_000,
            })
        } catch (error) {
            const failure = error as { stdout: Buffer; status: number | null }
            stdout = String(failure.stdout)
            status = failure.status
        }
        expect(status).toBe(1)
        expect(stdout).toContain('--skill needs a value')
    })
})
