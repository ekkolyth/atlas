import { spawn, spawnSync } from 'node:child_process'
import { join } from 'node:path'

type Context = {
    location: { directory: string }
    tool: {
        hook: (
            name: 'execute.before',
            callback: (event: { tool: string; input: unknown }) => void
        ) => Promise<unknown>
    }
}

export default {
    id: 'dev-stack',
    async setup(ctx: Context) {
        const toplevel = spawnSync('git', ['rev-parse', '--show-toplevel'], {
            cwd: ctx.location.directory,
            encoding: 'utf8',
        })
        const root =
            toplevel.status === 0
                ? toplevel.stdout.trim()
                : ctx.location.directory
        const guard = join(root, '.agents/hooks/dev-stack-guard.sh')
        spawn(guard, ['--run', 'reap'], {
            cwd: root,
            detached: true,
            stdio: 'ignore',
        }).unref()

        await ctx.tool.hook('execute.before', (event) => {
            const { command } = event.input as { command?: string }
            if (event.tool !== 'shell' || !command) return
            const result = spawnSync(guard, [command], {
                cwd: root,
                encoding: 'utf8',
            })
            if (result.status === 2) throw new Error(result.stderr.trim())
        })
    },
}
