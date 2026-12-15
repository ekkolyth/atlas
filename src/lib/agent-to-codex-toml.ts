import { basename } from 'node:path'
import { parseFrontmatter } from './parse-frontmatter'

// Control characters are dropped, not escaped. Escaping produces valid TOML,
// but a backslash-u escape decodes back into a real ESC the moment Codex parses
// the file — so an ANSI sequence smuggled into an agent's description would
// still reach whatever renders it. Tab and newline carry meaning; the rest
// of C0 and DEL are removed outright. Only control characters are touched:
// every other code point, emoji and non-Latin script included, passes through.
// Tested by code point rather than a character-class regex, which biome rejects
// outright (noControlCharactersInRegex) for the same reason it reads badly: the
// range is invisible in the source.
function isStrippable(character: string): boolean {
    if (character === '\t' || character === '\n') return false
    const codePoint = character.codePointAt(0)
    if (codePoint === undefined) return false
    return codePoint <= 0x1f || codePoint === 0x7f
}

function stripControlCharacters(s: string): string {
    return [...s.replace(/\r\n?/g, '\n')]
        .filter((character) => !isStrippable(character))
        .join('')
}

function toBasicString(s: string): string {
    return [...stripControlCharacters(s)].map(basicCharacter).join('')
}

// A basic string is single-line, so the two survivors still need escaping: a
// literal newline is illegal inside one, and a literal tab is legal but reads
// as indentation in a field that has none.
function basicCharacter(character: string): string {
    if (character === '\\') return '\\\\'
    if (character === '"') return '\\"'
    if (character === '\t') return '\\t'
    if (character === '\n') return '\\n'
    return character
}

function toMultilineBasicString(s: string): string {
    return [...stripControlCharacters(s)].map(multilineBasicCharacter).join('')
}

function multilineBasicCharacter(character: string): string {
    if (character === '\\') return '\\\\'
    if (character === '"') return '\\"'
    return character
}

interface Converted {
    name: string
    roleName: string
    toml: string
}

// Convert a Claude-shape agent MD (frontmatter with name + description,
// body prose) into Codex CLI's TOML shape: name / description /
// developer_instructions. Returns null when the MD isn't an agent (no
// name/description frontmatter — e.g. README, workflow doc) or when its
// frontmatter doesn't parse at all.
export function agentToCodexToml(
    mdPath: string,
    mdContent: string,
    nameSuffix = ''
): Converted | null {
    const parsed = parseFrontmatter(mdContent)
    if (!parsed.ok) return null
    const { data, content } = parsed
    const name = data.name
    const description = data.description
    if (typeof name !== 'string' || typeof description !== 'string') return null
    if (name.trim().length === 0 || description.trim().length === 0) return null

    const body = content.trim()
    const toml = [
        `name = "${toBasicString(`${name}${nameSuffix}`)}"`,
        `description = "${toBasicString(description)}"`,
        `developer_instructions = """`,
        toMultilineBasicString(body),
        `"""`,
        '',
    ].join('\n')

    return {
        name: basename(mdPath, '.md'),
        roleName: `${name}${nameSuffix}`,
        toml,
    }
}
