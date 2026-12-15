import { execFileSync } from 'node:child_process'
import { mkdtempSync, readdirSync, realpathSync, statSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

export function makeTempRepo(prefix: string): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)))
    execFileSync('git', ['init', '-q'], { cwd: root })
    return root
}

export function filesUnder(dir: string): string[] {
    return readdirSync(dir).flatMap((name) => {
        const path = join(dir, name)
        return statSync(path).isDirectory() ? filesUnder(path) : [path]
    })
}
