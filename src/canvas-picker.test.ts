// @vitest-environment happy-dom

import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, beforeEach, describe, expect, it } from 'vitest'
import { contentRoot } from './paths'

const PICK_HTML = `
<div data-canvas-pick="Hero">
    <div data-canvas-option="A">a</div>
    <div data-canvas-option="B" hidden>b</div>
</div>`

function mountPick() {
    const app = document.getElementById('app')
    if (app) app.innerHTML = PICK_HTML
}

async function flush() {
    await new Promise((resolve) => setTimeout(resolve, 0))
}

function toolbarButtons() {
    const toolbar = document.getElementById('canvas-picker-toolbar')
    return Array.from(toolbar?.querySelectorAll('button') ?? [])
}

describe('canvas picker', () => {
    beforeAll(() => {
        const source = readFileSync(
            join(contentRoot, 'skills/canvas/scripts/picker.js'),
            'utf8'
        )
        new Function(source)()
    })

    beforeEach(async () => {
        document.body.innerHTML = ''
        await flush()
        document.body.innerHTML = '<div id="app"></div>'
        await flush()
        mountPick()
        await flush()
    })

    it('shows the chosen option and marks its button pressed', () => {
        const [first, second] = toolbarButtons()
        second?.click()
        const options = document.querySelectorAll('[data-canvas-option]')
        expect((options[0] as HTMLElement).hidden).toBe(true)
        expect((options[1] as HTMLElement).hidden).toBe(false)
        expect(first?.getAttribute('aria-pressed')).toBe('false')
        expect(second?.getAttribute('aria-pressed')).toBe('true')
    })

    it('binds the buttons to a remounted subtree with identical labels', async () => {
        mountPick()
        await flush()
        const options = document.querySelectorAll('[data-canvas-option]')
        const [first, second] = toolbarButtons()
        second?.click()
        expect((options[0] as HTMLElement).hidden).toBe(true)
        expect((options[1] as HTMLElement).hidden).toBe(false)
        expect(first?.getAttribute('aria-pressed')).toBe('false')
        expect(second?.getAttribute('aria-pressed')).toBe('true')
    })

    it('keeps the toolbar and its focus when the same elements are re-rendered', async () => {
        const button = toolbarButtons()[1] as HTMLButtonElement
        button.focus()
        document
            .querySelector('[data-canvas-pick]')
            ?.setAttribute('data-canvas-pick', 'Hero')
        await flush()
        expect(toolbarButtons()[1]).toBe(button)
        expect(document.activeElement).toBe(button)
    })
})
