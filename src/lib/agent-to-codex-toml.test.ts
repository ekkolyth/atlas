import { describe, expect, it } from 'vitest'
import { agentToCodexToml } from './agent-to-codex-toml'

const agent = (frontmatter: string, body = 'Do the thing.') =>
    `---\n${frontmatter}\n---\n\n${body}\n`

describe('agentToCodexToml', () => {
    it('emits name, description and developer_instructions', () => {
        const out = agentToCodexToml(
            'gis-analyst.md',
            agent('name: GIS Analyst\ndescription: Maps things.', 'Be useful.')
        )
        expect(out?.name).toBe('gis-analyst')
        expect(out?.toml).toContain('name = "GIS Analyst"')
        expect(out?.toml).toContain('description = "Maps things."')
        expect(out?.toml).toContain('developer_instructions = """')
        expect(out?.toml).toContain('Be useful.')
    })

    it('escapes quotes and backslashes in a basic string', () => {
        const out = agentToCodexToml(
            'a.md',
            agent('name: A\ndescription: \'Does the "good" thing.\'')
        )
        expect(out?.toml).toContain(
            'description = "Does the \\"good\\" thing."'
        )
    })

    it('removes invalid control characters from emitted TOML string fields', () => {
        const out = agentToCodexToml(
            'a.md',
            agent(
                'name: "A\\egent"\ndescription: "Does the\\ething."',
                'Keep\u0004going.'
            )
        )

        expect(out).not.toBeNull()
        expect(out?.toml).not.toContain('\u001b')
        expect(out?.toml).not.toContain('\u0004')
        expect(out?.toml).toContain('name = "Agent"')
        expect(out?.toml).toContain('description = "Does thething."')
        expect(out?.toml).toContain('Keepgoing.')
    })

    // Stripping is the destructive direction: over-reach here would silently
    // mangle real content instead of failing loudly. Tab and newline are the
    // control characters that carry meaning, and nothing outside C0/DEL is a
    // control character at all.
    it('keeps tabs, newlines and non-latin text', () => {
        const out = agentToCodexToml(
            'i18n.md',
            agent(
                'name: I18n\ndescription: Translates.',
                'Step\tone\n\n步骤二 🎯'
            )
        )

        expect(out?.toml).toContain('Step\tone')
        expect(out?.toml).toContain('步骤二 🎯')
    })

    it('returns null for a non-agent file', () => {
        expect(agentToCodexToml('README.md', '# Readme\n\nProse.\n')).toBeNull()
        expect(
            agentToCodexToml('workflow.md', agent('title: W\nstatus: draft'))
        ).toBeNull()
    })

    it('returns null for frontmatter that does not parse', () => {
        // Real agency-agents shape: an unquoted description holding a `: `, which
        // YAML reads as a nested mapping and rejects.
        expect(
            agentToCodexToml(
                'dx.md',
                agent(
                    'name: DX Engineer\ndescription: Builds great DX: intuitive command design, and: more'
                )
            )
        ).toBeNull()
    })

    it('removes control characters from developer instructions', () => {
        const out = agentToCodexToml(
            'mobile.md',
            agent(
                'name: Mobile\ndescription: Builds apps.',
                '## =\u0004 Workflow'
            )
        )

        expect(out?.toml).toContain('## = Workflow')
        expect(out?.toml).not.toContain(String.fromCharCode(4))
    })
})
