import type { ParsedRule } from './parse'

export function emitClaude(rule: ParsedRule): {
    outPath: string
    content: string
} {
    const body = rule.body.endsWith('\n') ? rule.body : `${rule.body}\n`
    const globs = rule.frontmatter.applyTo ?? []
    if (rule.frontmatter.alwaysApply === true || globs.length === 0) {
        return { outPath: rule.relPath, content: body }
    }
    const paths = globs.map((glob) => `  - "${glob}"`).join('\n')
    return {
        outPath: rule.relPath,
        content: `---\npaths:\n${paths}\n---\n\n${body}`,
    }
}
