import {
    existsSync,
    mkdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import ts from 'typescript'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { contentRoot } from './paths'
import { makeTempRepo } from './test-utils'

const templates = join(contentRoot, 'skills', 'dev-stack', 'templates')

type HookCommand = { type: string; command: string; timeout?: number }
type HookGroup = { matcher?: string; hooks: HookCommand[] }
type HookConfig = { hooks: Record<string, HookGroup[]> }

function load(name: string): HookConfig {
    return JSON.parse(readFileSync(join(templates, name), 'utf8')) as HookConfig
}

function commandsFor(config: HookConfig, event: string): string[] {
    return (config.hooks[event] ?? []).flatMap((group) =>
        group.hooks.map((hook) => hook.command)
    )
}

describe.each(['claude-settings.json', 'codex-hooks.json'])('%s', (name) => {
    const config = load(name)

    it('guards Bash before it runs', () => {
        expect(config.hooks.PreToolUse).toHaveLength(1)
        const group = config.hooks.PreToolUse?.[0]
        expect(group?.matcher).toBe('Bash')
        expect(group?.hooks[0]?.type).toBe('command')
        expect(group?.hooks[0]?.command).toMatch(
            /\.agents\/hooks\/dev-stack-guard\.sh$/
        )
    })

    it('runs every hook as a command', () => {
        const types = Object.values(config.hooks).flatMap((groups) =>
            groups.flatMap((group) => group.hooks.map((hook) => hook.type))
        )
        expect(new Set(types)).toEqual(new Set(['command']))
    })

    it('reaps stale stacks at session start without printing into context', () => {
        expect(commandsFor(config, 'SessionStart')).toEqual([
            expect.stringMatching(
                /dev-stack-guard\.sh --run reap >\/dev\/null$/
            ),
        ])
    })

    it('starts down in the background at session end', () => {
        expect(commandsFor(config, 'SessionEnd')).toEqual([
            expect.stringMatching(/dev-stack-guard\.sh --run down --detach$/),
        ])
    })
})

it('keeps the Codex session-end hook inside its 3-second limit', () => {
    const timeout =
        load('codex-hooks.json').hooks.SessionEnd?.[0]?.hooks[0]?.timeout
    expect(timeout).toBeLessThanOrEqual(3)
})

describe('opencode-plugin.ts', () => {
    const source = readFileSync(join(templates, 'opencode-plugin.ts'), 'utf8')

    // syntax only: OpenCode's plugin types aren't installed here, and adding
    // @opencode-ai/plugin is a new dependency the user hasn't approved
    it('is valid TypeScript', () => {
        const result = ts.transpileModule(source, {
            reportDiagnostics: true,
            compilerOptions: {
                module: ts.ModuleKind.ESNext,
                target: ts.ScriptTarget.ESNext,
            },
        })
        expect(result.diagnostics ?? []).toEqual([])
    })

    it('registers the V2 execute.before tool hook', () => {
        expect(source).toContain('.agents/hooks/dev-stack-guard.sh')
        expect(source).toContain("'--run', 'reap'")
        expect(source).toContain('ctx.tool.hook')
        expect(source).toContain('execute.before')
        expect(source).not.toContain('tool.execute.before')
    })

    let root = ''
    afterEach(() => rmSync(root, { recursive: true, force: true }))

    it('reaps on setup and blocks a shell call the guard rejects', async () => {
        root = makeTempRepo('opencode-plugin-')
        const subdirectory = join(root, 'apps', 'web')
        mkdirSync(subdirectory, { recursive: true })
        const hooks = join(root, '.agents', 'hooks')
        mkdirSync(hooks, { recursive: true })
        const log = join(root, 'calls.log')
        writeFileSync(
            join(hooks, 'dev-stack-guard.sh'),
            `#!/bin/sh\necho "$@" >> ${log}\nif [ "$1" = "bad" ]; then echo "blocked: bad" >&2; exit 2; fi\n`,
            { mode: 0o755 }
        )
        const entry = join(root, 'plugin.ts')
        writeFileSync(entry, source)

        const plugin = (await import(pathToFileURL(entry).href)).default
        let hook: (event: unknown) => unknown = () => undefined
        await plugin.setup({
            location: { directory: subdirectory },
            tool: {
                hook: async (name: string, callback: typeof hook) => {
                    expect(name).toBe('execute.before')
                    hook = callback
                },
            },
        })

        await vi.waitFor(() =>
            expect(readFileSync(log, 'utf8')).toBe('--run reap\n')
        )
        await hook({ tool: 'shell', input: { command: 'ls' } })
        await hook({ tool: 'read', input: { command: 'bad' } })
        await hook({ tool: 'shell', input: {} })
        await expect(async () =>
            hook({ tool: 'shell', input: { command: 'bad' } })
        ).rejects.toThrow('blocked: bad')
        expect(readFileSync(log, 'utf8')).toBe('--run reap\nls\nbad\n')
    })

    it('returns from setup before a slow reap finishes', async () => {
        root = makeTempRepo('opencode-plugin-slow-')
        const hooks = join(root, '.agents', 'hooks')
        mkdirSync(hooks, { recursive: true })
        const done = join(root, 'reap.done')
        writeFileSync(
            join(hooks, 'dev-stack-guard.sh'),
            `#!/bin/sh\nsleep 2\ntouch ${done}\n`,
            { mode: 0o755 }
        )
        const entry = join(root, 'plugin.ts')
        writeFileSync(entry, source)

        const plugin = (await import(pathToFileURL(entry).href)).default
        await plugin.setup({
            location: { directory: root },
            tool: { hook: async () => undefined },
        })

        expect(existsSync(done)).toBe(false)
        await vi.waitFor(() => expect(existsSync(done)).toBe(true), {
            timeout: 8000,
        })
    })
})
