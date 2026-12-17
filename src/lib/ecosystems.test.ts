import { describe, expect, it } from 'vitest'
import { emptyByEcosystem, parseBuildEcosystems } from './ecosystems'

function validShape() {
    const e = emptyByEcosystem
    return {
        rules: {
            claude: e(),
            cursor: e(),
            opencode: e(),
            codex: e(),
            copilot: e(),
            zed: e(),
        },
        skills: e(),
    }
}

describe('parseBuildEcosystems', () => {
    it('accepts the shape build.ts writes', () => {
        const shape = validShape()
        expect(parseBuildEcosystems(shape)).toEqual(shape)
    })

    it('names rules.zed when it is missing', () => {
        const { zed: _zed, ...rules } = validShape().rules
        expect(() => parseBuildEcosystems({ ...validShape(), rules })).toThrow(
            /rules\.zed/
        )
    })

    it('names skills.go when it is not a list of strings', () => {
        const shape = validShape()
        expect(() =>
            parseBuildEcosystems({
                ...shape,
                skills: { ...shape.skills, go: [1] },
            })
        ).toThrow(/skills\.go/)
    })
})
