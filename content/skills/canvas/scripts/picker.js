// Variant picker for the user's own app. Loaded by a <script> tag the agent
// adds to the app; it reads no URL parameters, makes no network calls, and
// sends no events. Styles are inline because the app does not load the canvas
// theme.
;(() => {
    const TOOLBAR_ID = 'canvas-picker-toolbar'
    const FONT =
        'system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",sans-serif'

    function optionsOf(pick) {
        return Array.from(pick.children).filter((child) =>
            child.hasAttribute('data-canvas-option')
        )
    }

    function show(options, chosen) {
        for (const option of options) {
            option.hidden = option !== chosen
        }
    }

    function buildButton(options, option, buttons) {
        const button = document.createElement('button')
        button.type = 'button'
        button.textContent = option.getAttribute('data-canvas-option')
        button.style.cssText =
            'font:inherit;padding:4px 10px;border-radius:6px;cursor:pointer;' +
            'border:1px solid #52525b;background:#27272a;color:#fafafa'
        button.setAttribute('aria-pressed', String(!option.hidden))
        button.addEventListener('click', () => {
            show(options, option)
            for (const other of buttons) {
                other.setAttribute('aria-pressed', String(other === button))
            }
        })
        return button
    }

    function buildRow(pick) {
        const options = optionsOf(pick)
        const row = document.createElement('div')
        row.style.cssText = 'display:flex;gap:6px;align-items:center'
        const label = document.createElement('span')
        label.textContent = pick.getAttribute('data-canvas-pick')
        label.style.cssText = 'margin-right:4px;opacity:.7'
        row.appendChild(label)
        const buttons = []
        for (const option of options) {
            const button = buildButton(options, option, buttons)
            buttons.push(button)
            row.appendChild(button)
        }
        return row
    }

    function signatureOf(picks) {
        return JSON.stringify(
            picks.map((pick) => [
                pick.getAttribute('data-canvas-pick'),
                optionsOf(pick).map((option) =>
                    option.getAttribute('data-canvas-option')
                ),
            ])
        )
    }

    // Rebuilding the buttons drops focus and the pressed state, so only do it
    // when the labels, their order, or the elements the buttons are bound to
    // changed. A remount with identical labels leaves the old buttons holding
    // detached elements.
    let renderedSignature = ''
    let renderedElements = []

    function elementsOf(picks) {
        return picks.flatMap((pick) => [pick, ...optionsOf(pick)])
    }

    function sameElements(left, right) {
        return (
            left.length === right.length &&
            left.every((element, index) => element === right[index])
        )
    }

    function render() {
        const picks = Array.from(
            document.querySelectorAll('[data-canvas-pick]')
        )
        const existing = document.getElementById(TOOLBAR_ID)
        if (picks.length === 0) {
            existing?.remove()
            renderedSignature = ''
            renderedElements = []
            return
        }
        const signature = signatureOf(picks)
        const elements = elementsOf(picks)
        if (
            existing &&
            signature === renderedSignature &&
            sameElements(elements, renderedElements)
        ) {
            return
        }
        renderedSignature = signature
        renderedElements = elements
        const toolbar = existing ?? document.createElement('div')
        toolbar.id = TOOLBAR_ID
        toolbar.style.cssText =
            'position:fixed;bottom:16px;left:50%;transform:translateX(-50%);' +
            'z-index:2147483647;display:flex;flex-direction:column;gap:6px;' +
            'padding:8px 12px;border-radius:10px;font:13px/1.4 ' +
            FONT +
            ';background:#18181b;color:#fafafa;border:1px solid #3f3f46;' +
            'box-shadow:0 4px 16px rgba(0,0,0,.35)'
        toolbar.replaceChildren(...picks.map(buildRow))
        if (!existing) document.body.appendChild(toolbar)
    }

    // The toolbar lives under body, so ignore mutations it causes itself.
    let scheduled = false
    function scheduleRender() {
        if (scheduled) return
        scheduled = true
        queueMicrotask(() => {
            scheduled = false
            observer.disconnect()
            render()
            observe()
        })
    }

    const observer = new MutationObserver(scheduleRender)
    function observe() {
        observer.observe(document.body, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ['data-canvas-pick', 'data-canvas-option'],
        })
    }

    function start() {
        render()
        observe()
    }

    if (document.body) start()
    else document.addEventListener('DOMContentLoaded', start)
})()
