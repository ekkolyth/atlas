import { describe, expect, it } from 'vitest'
import { agentToOpencodeMd } from './agent-to-opencode-md'

const agent = (frontmatter: string, body = 'Do the thing.') =>
    `---\n${frontmatter}\n---\n\n${body}\n`

describe('agentToOpencodeMd', () => {
    it('maps a named colour to hex', () => {
        const out = agentToOpencodeMd(
            'gis-analyst.md',
            agent('name: GIS Analyst\ndescription: Maps things.\ncolor: teal')
        )
        expect(out?.md).toContain('color: "#008080"')
        expect(out?.md).not.toContain('teal')
    })

    it('drops the scalar tools field opencode rejects', () => {
        const out = agentToOpencodeMd(
            'growth.md',
            agent(
                'name: Growth Hacker\ndescription: Grows.\ntools: WebFetch, WebSearch, Read'
            )
        )
        expect(out?.md).not.toContain('tools')
    })

    it('drops claude-only emoji and vibe', () => {
        const out = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: B.\nemoji: 🖥️\nvibe: chill')
        )
        expect(out?.md).not.toContain('emoji')
        expect(out?.md).not.toContain('vibe')
    })

    it('emits mode: subagent', () => {
        const out = agentToOpencodeMd('a.md', agent('name: A\ndescription: B.'))
        expect(out?.md).toContain('mode: subagent')
    })

    it('normalises an existing hex to uppercase and keeps it quoted', () => {
        const out = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: B.\ncolor: "#059669"')
        )
        expect(out?.md).toContain('color: "#059669"')
    })

    it('maps navy and slate, which the upstream map omits', () => {
        const navy = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: B.\ncolor: navy')
        )
        expect(navy?.md).toContain('color: "#000080"')
        const slate = agentToOpencodeMd(
            'b.md',
            agent('name: B\ndescription: C.\ncolor: slate')
        )
        expect(slate?.md).toContain('color: "#64748B"')
    })

    it('falls back to grey for an unmapped colour name', () => {
        const out = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: B.\ncolor: chartreuse')
        )
        expect(out?.md).toContain('color: "#6B7280"')
    })

    it('falls back to grey when colour is missing entirely', () => {
        const out = agentToOpencodeMd('a.md', agent('name: A\ndescription: B.'))
        expect(out?.md).toContain('color: "#6B7280"')
    })

    it('returns null for a non-agent file so it is never emitted', () => {
        expect(
            agentToOpencodeMd('README.md', '# Readme\n\nJust prose.\n')
        ).toBeNull()
        expect(
            agentToOpencodeMd(
                'workflow.md',
                agent('title: Workflow\nstatus: draft')
            )
        ).toBeNull()
    })

    it('returns null for frontmatter that does not parse', () => {
        // Real agency-agents shape: an unquoted description holding a `: `, which
        // YAML reads as a nested mapping and rejects.
        expect(
            agentToOpencodeMd(
                'dx.md',
                agent(
                    'name: DX Engineer\ndescription: Builds great DX: intuitive command design, and: more'
                )
            )
        ).toBeNull()
    })

    it('escapes a description containing a colon and quotes', () => {
        const out = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: \'Does X: the "good" way.\'')
        )
        expect(out?.md).toContain('description: "Does X: the \\"good\\" way."')
    })

    it('preserves the body', () => {
        const out = agentToOpencodeMd(
            'a.md',
            agent('name: A\ndescription: B.', '## Role\n\nBe useful.')
        )
        expect(out?.md).toContain('## Role')
        expect(out?.md).toContain('Be useful.')
    })
})
