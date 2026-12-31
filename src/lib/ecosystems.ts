import type { AtlasAgent } from '../tarball'

const ECOSYSTEMS = ['typescript', 'react', 'go', 'rust', 'db', 'lua'] as const

type Ecosystem = (typeof ECOSYSTEMS)[number]

function parseEcosystem(value: unknown, source: string): Ecosystem | undefined {
    if (value === undefined) return undefined
    const match = ECOSYSTEMS.find((ecosystem) => ecosystem === value)
    if (!match) {
        throw new Error(
            `${source}: unknown ecosystem ${JSON.stringify(value)}; expected one of ${ECOSYSTEMS.join(', ')}`
        )
    }
    return match
}

function ecosystemMarker(ecosystem: Ecosystem): string {
    return `<!-- atlas:ecosystem=${ecosystem} -->`
}

function emptyByEcosystem(): Record<Ecosystem, string[]> {
    return { typescript: [], react: [], go: [], rust: [], db: [], lua: [] }
}

// dist/ecosystems.json, written by build.ts and read only by tarball.ts
interface BuildEcosystems {
    // paths under dist/rules/<agent>/
    rules: Record<AtlasAgent, Record<Ecosystem, string[]>>
    // skill directory names
    skills: Record<Ecosystem, string[]>
}

function readKey(value: object, key: string): unknown {
    return Reflect.get(value, key)
}

function parseEcosystemLists(
    value: unknown,
    path: string
): Record<Ecosystem, string[]> {
    if (typeof value !== 'object' || value === null) {
        throw new Error(`dist/ecosystems.json: ${path} must be an object`)
    }
    const out = emptyByEcosystem()
    for (const key of ECOSYSTEMS) {
        const list = readKey(value, key)
        if (
            !Array.isArray(list) ||
            !list.every((item) => typeof item === 'string')
        ) {
            throw new Error(
                `dist/ecosystems.json: ${path}.${key} must be a list of strings`
            )
        }
        out[key] = [...list]
    }
    return out
}

function parseBuildEcosystems(value: unknown): BuildEcosystems {
    if (typeof value !== 'object' || value === null) {
        throw new Error('dist/ecosystems.json: must be an object')
    }
    const rulesValue = readKey(value, 'rules')
    if (typeof rulesValue !== 'object' || rulesValue === null) {
        throw new Error('dist/ecosystems.json: rules must be an object')
    }
    const rulesFor = (agent: AtlasAgent) =>
        parseEcosystemLists(readKey(rulesValue, agent), `rules.${agent}`)
    return {
        rules: {
            claude: rulesFor('claude'),
            cursor: rulesFor('cursor'),
            opencode: rulesFor('opencode'),
            codex: rulesFor('codex'),
            copilot: rulesFor('copilot'),
            zed: rulesFor('zed'),
        },
        skills: parseEcosystemLists(readKey(value, 'skills'), 'skills'),
    }
}

export type { BuildEcosystems, Ecosystem }
export {
    ECOSYSTEMS,
    ecosystemMarker,
    emptyByEcosystem,
    parseBuildEcosystems,
    parseEcosystem,
}
