import { readFileSync } from 'node:fs'
import { relative } from 'node:path'
import matter from 'gray-matter'
import { type Ecosystem, parseEcosystem } from './ecosystems'

export interface RuleFrontmatter {
    alwaysApply?: boolean
    applyTo?: string[]
    description?: string
    ecosystem?: Ecosystem
}

export interface ParsedRule {
    body: string
    frontmatter: RuleFrontmatter
    relPath: string
}

export class RuleParseError extends Error {
    constructor(message: string) {
        super(message)
        this.name = 'RuleParseError'
    }
}

export function parseRule(absPath: string, srcRoot: string): ParsedRule {
    const raw = readFileSync(absPath, 'utf8')
    const parsed = matter(raw)
    const fm = parsed.data as Record<string, unknown>

    const frontmatter: RuleFrontmatter = {}
    if (typeof fm.description === 'string')
        frontmatter.description = fm.description
    if (typeof fm.applyTo === 'string') {
        frontmatter.applyTo = fm.applyTo
            .split(',')
            .map((part) => part.trim())
            .filter((part) => part.length > 0)
    }
    if (typeof fm.alwaysApply === 'boolean')
        frontmatter.alwaysApply = fm.alwaysApply
    const ecosystem = parseEcosystem(fm.ecosystem, relative(srcRoot, absPath))
    if (ecosystem) frontmatter.ecosystem = ecosystem

    if (frontmatter.applyTo && frontmatter.alwaysApply === true) {
        throw new RuleParseError(
            `${relative(srcRoot, absPath)}: applyTo and alwaysApply:true are mutually exclusive`
        )
    }

    return {
        relPath: relative(srcRoot, absPath),
        frontmatter,
        body: parsed.content.replace(/^\n+/, ''),
    }
}
