import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { contentRoot } from './paths'
import { filesUnder } from './test-utils'

describe('shared working paths', () => {
    it('does not point content at the old Claude home', () => {
        const stale = filesUnder(contentRoot).filter((path) =>
            /\.claude\/(atlas|docs|scratch|logs|state|watch|rules\/local)/.test(
                readFileSync(path, 'utf8')
            )
        )
        expect(stale).toEqual([])
    })
})
