import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'
import { makeTempRepo } from './test-utils'

const script = join(contentRoot, 'skills', 'atlas-log', 'scripts', 'workspace')
const reviewPackage = join(
    contentRoot,
    'skills',
    'implement',
    'scripts',
    'review-package'
)
const gitEnv = {
    ...process.env,
    GIT_AUTHOR_NAME: 't',
    GIT_AUTHOR_EMAIL: 't@example.com',
    GIT_COMMITTER_NAME: 't',
    GIT_COMMITTER_EMAIL: 't@example.com',
}

describe('atlas-log workspace', () => {
    it('prints and creates the run folder', () => {
        const root = makeTempRepo('atlas-log-')
        const out = execFileSync(
            script,
            ['implement', '2026-11-25-EKK-40-logs'],
            {
                cwd: root,
                encoding: 'utf8',
            }
        ).trim()
        expect(out).toBe(
            join(root, '.agents/logs/implement/2026-11-25-EKK-40-logs')
        )
        expect(existsSync(out)).toBe(true)
    })

    it.each([
        [['Implement', '2026-11-25-logs']],
        [['implement', 'logs-without-date']],
        [['implement']],
        [['implement', '2026-11-25-logs', 'extra']],
    ])('rejects %j with exit 2 and creates nothing', (args) => {
        const root = makeTempRepo('atlas-log-')
        const result = spawnSync(script, args, { cwd: root, encoding: 'utf8' })
        expect(result.status).toBe(2)
        expect(existsSync(join(root, '.agents'))).toBe(false)
    })

    it.each([
        [['implement', 'logs-without-date']],
        [['Implement', '2026-11-25-logs']],
    ])('review-package with an OUTFILE still rejects %j', (names) => {
        const root = makeTempRepo('atlas-log-')
        execFileSync('git', ['commit', '--allow-empty', '-q', '-m', 'a'], {
            cwd: root,
            env: gitEnv,
        })
        const result = spawnSync(
            reviewPackage,
            [...names, 'HEAD', 'HEAD', join(root, 'out.diff')],
            { cwd: root, encoding: 'utf8' }
        )
        expect(result.status).not.toBe(0)
        expect(existsSync(join(root, 'out.diff'))).toBe(false)
    })
})
