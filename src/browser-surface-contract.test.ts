import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'

const canvasRoot = join(contentRoot, 'skills', 'canvas')
const dreamRoot = join(contentRoot, 'skills', 'dream')
const architectureRoot = join(contentRoot, 'skills', 'architecture')
const browserThemePath = join(canvasRoot, 'scripts', 'browser-theme.css')
const compassPath =
    'm16.24 7.76-1.804 5.411a2 2 0 0 1-1.265 1.265L7.76 16.24l1.804-5.411a2 2 0 0 1 1.265-1.265z'

function read(path: string): string {
    return readFileSync(path, 'utf8')
}

describe('atlas browser surfaces', () => {
    it('ships the canvas portable atlas browser theme', () => {
        expect(existsSync(browserThemePath)).toBe(true)
        if (!existsSync(browserThemePath)) return

        const theme = read(browserThemePath)

        expect(theme).toContain('Satoshi')
        expect(theme).toContain('Atkinson Hyperlegible Mono')
        expect(theme).toContain('--radius: 0.625rem')
        expect(theme).toContain('--background:')
        expect(theme).toContain('--card:')
        expect(theme).toContain('--success:')
        expect(theme).toContain('--warning:')
        expect(theme).toContain('--destructive:')
        expect(theme).toContain('--sidebar: oklch(0.1221 0 0)')
        expect(theme).toContain('--sidebar-foreground: oklch(1 0 0)')
        expect(theme).toMatch(/prefers-color-scheme:\s*dark/)
        expect(theme).toContain('atlas-brand')
        expect(theme).toContain('atlas-mark')
        expect(theme).toContain('atlas-wordmark')
        expect(theme).toContain('<circle cx="12" cy="12" r="10"/>')
        expect(theme).toContain(compassPath)
        expect(theme).not.toContain('ekko-')
        expect(theme).not.toContain('EkkoOS')
    })

    it('makes every canvas page consume the shared theme', () => {
        const frame = read(join(canvasRoot, 'scripts', 'frame-template.html'))
        const server = read(join(canvasRoot, 'scripts', 'server.js'))
        const helper = read(join(canvasRoot, 'scripts', 'helper.js'))

        expect(frame).toContain('BROWSER_THEME')
        expect(frame).toContain(compassPath)
        expect(frame).toContain('>atlas<')
        expect(frame).not.toContain('EkkoOS')
        expect(frame).not.toMatch(/system-ui|zinc|blue-\d{3}/i)
        expect(server).toMatch(/readFileSync\([\s\S]*browser-theme\.css/)
        expect(server).toMatch(/^import .* from 'node:/m)
        expect(server).toContain('fileURLToPath(import.meta.url)')
        expect(server).toContain('export {')
        expect(server).not.toMatch(/require\(|module\.exports/)
        expect(server).toContain('browserTheme')
        expect(server).toContain(compassPath)
        expect(server).toMatch(/browserBrand[\s\S]*>atlas</)
        expect(server).not.toContain('EkkoOS')
        expect(server).not.toMatch(/font-family:\s*system-ui|#f4f4f5|#18181b/)
        expect(helper).toMatch(/font-family:\s*var\(--font-sans\)/)
        expect(helper).not.toMatch(/font-family:\s*system-ui|rgb\(24 24 27/)
        expect(helper).toContain(
            "connecting: ['Connecting…', 'var(--muted-foreground)']"
        )
        expect(helper).toContain(
            "disconnected: ['Disconnected', 'var(--destructive)']"
        )
        expect(helper).not.toMatch(/--text-tertiary|--error/)
        expect(server).toMatch(/function bootstrapPage[\s\S]*standalonePage/)
        expect(server).toMatch(
            /function bootstrapPage[\s\S]*sessionStorage\.setItem/
        )
        expect(server).toMatch(
            /function bootstrapPage[\s\S]*location\.replace\('\/'\)/
        )
    })

    it('uses canvas identifiers throughout its runtime protocol', () => {
        const helper = read(join(canvasRoot, 'scripts', 'helper.js'))
        const server = read(join(canvasRoot, 'scripts', 'server.js'))
        const startServer = read(join(canvasRoot, 'scripts', 'start-server.sh'))
        const stopServer = read(join(canvasRoot, 'scripts', 'stop-server.sh'))
        const runtime = [helper, server, startServer, stopServer].join('\n')

        expect(runtime).not.toMatch(
            new RegExp(['brain', 'storm'].join(''), 'i')
        )
        expect(runtime).not.toMatch(/dream/i)
        expect(helper).toContain('__canvasHelper')
        expect(helper).toContain("'canvas-session-key'")
        expect(helper).toContain('window.atlasCanvas')
        expect(server).toMatch(/canvas-key-\$\{PORT\}/)
        expect(server).toContain('process.env.CANVAS_')
        expect(startServer).toContain('CANVAS_DIR=')
        expect(startServer).toContain('--canvas-server-id=')
        expect(stopServer).toContain('--canvas-server-id=')
    })

    it('has Architecture render its report on canvas', () => {
        const skill = read(join(architectureRoot, 'SKILL.md'))
        const report = read(join(architectureRoot, 'HTML-REPORT.md'))

        expect(skill).toContain('../canvas/scripts/start-server.sh')
        expect(skill).toContain('--skill architecture')
        expect(skill).not.toContain('xdg-open')
        expect(skill).not.toContain('TMPDIR')
        expect(report).toContain('../canvas/scripts/browser-theme.css')
        expect(report).toContain('atlas-brand')
        expect(report).toContain(compassPath)
        expect(report).toContain('<circle cx="12" cy="12" r="10"')
        expect(report).toContain('>atlas<')
        expect(report).not.toContain('ekko-')
        expect(report).not.toContain('EkkoOS')
        expect(report).toContain('background: var(--sidebar);')
        expect(report).toContain('color: var(--sidebar-foreground);')
        expect(report).toMatch(
            /Architecture review[\s\S]*\{\{repo name\}\}[\s\S]*\{\{date\}\}/
        )
    })

    it('has Dream offer canvas with the agreed text', () => {
        const skill = read(join(dreamRoot, 'SKILL.md'))

        expect(skill).toContain('../canvas/SKILL.md')
        expect(skill).toContain(
            "This next part is easier to show than tell. Want me to put mockups and diagrams in front of you as we go? If you're on a different machine, tell me and I'll make it reachable from there."
        )
    })

    it('does not prescribe the generic stone, slate, indigo, or serif report', () => {
        const report = read(join(architectureRoot, 'HTML-REPORT.md'))

        expect(report).not.toContain('bg-stone-50')
        expect(report).not.toContain('text-slate-900')
        expect(report).not.toMatch(/border-slate-/)
        expect(report).not.toMatch(/indigo/i)
        expect(report).not.toMatch(/serif optional|font-serif/i)
    })
})
