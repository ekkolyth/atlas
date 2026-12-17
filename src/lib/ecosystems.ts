const ECOSYSTEMS = ['typescript', 'react', 'go', 'rust', 'db'] as const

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
    return { typescript: [], react: [], go: [], rust: [], db: [] }
}

export type { Ecosystem }
export { ECOSYSTEMS, ecosystemMarker, emptyByEcosystem, parseEcosystem }
