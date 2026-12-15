import { parseFrontmatter } from './parse-frontmatter'

// Named colours the agency agents use, mapped to the hex opencode requires.
// Lifted from upstream agency-agents' resolve_opencode_color(), plus
// `navy` and `slate` — absent upstream, so those agents rendered grey.
const COLOR_HEX: Record<string, string> = {
    amber: '#F59E0B',
    blue: '#3498DB',
    cyan: '#00FFFF',
    fuchsia: '#D946EF',
    gold: '#EAB308',
    gray: '#6B7280',
    green: '#2ECC71',
    indigo: '#6366F1',
    lime: '#84CC16',
    'metallic-blue': '#3B82F6',
    navy: '#000080',
    'neon-cyan': '#06B6D4',
    'neon-green': '#10B981',
    orange: '#F39C12',
    pink: '#E84393',
    purple: '#9B59B6',
    red: '#E74C3C',
    rose: '#F43F5E',
    slate: '#64748B',
    teal: '#008080',
    violet: '#8B5CF6',
    yellow: '#EAB308',
}

const FALLBACK_HEX = '#6B7280'

function resolveColor(raw: unknown): string {
    if (typeof raw !== 'string') return FALLBACK_HEX
    const value = raw.trim().toLowerCase()
    const mapped = COLOR_HEX[value] ?? value
    const bare = mapped.startsWith('#') ? mapped.slice(1) : mapped
    if (/^[0-9a-f]{6}$/i.test(bare)) return `#${bare.toUpperCase()}`
    return FALLBACK_HEX
}

// A YAML double-quoted scalar accepts JSON string escaping, so this keeps
// colons and quotes inside a description from breaking the frontmatter.
function yamlString(value: string): string {
    return JSON.stringify(value)
}

interface Converted {
    md: string
}

// Convert a Claude-shape agent MD into opencode's agent shape. opencode
// validates every .md under its agents directory, so anything without a
// name + description (README, workflow example, strategy doc) is not an agent
// and must not be emitted at all — returning null drops it. Frontmatter that
// doesn't parse is dropped the same way.
export function agentToOpencodeMd(
    _mdPath: string,
    mdContent: string
): Converted | null {
    const parsed = parseFrontmatter(mdContent)
    if (!parsed.ok) return null
    const { data, content } = parsed
    const name = data.name
    const description = data.description
    if (typeof name !== 'string' || typeof description !== 'string') return null
    if (name.trim().length === 0 || description.trim().length === 0) return null

    // `tools`, `emoji`, and `vibe` are Claude-only. opencode rejects a scalar
    // `tools` outright, and ignores the rest — so none of them are carried.
    const frontmatter = [
        '---',
        `name: ${yamlString(name)}`,
        `description: ${yamlString(description)}`,
        'mode: subagent',
        `color: "${resolveColor(data.color)}"`,
        '---',
    ].join('\n')

    return { md: `${frontmatter}\n\n${content.trim()}\n` }
}
