import type { ParsedRule } from './parse'

export function emitCursor(rule: ParsedRule): {
    outPath: string
    content: string
} {
    const lines: string[] = ['---']
    if (rule.frontmatter.description) {
        const escaped = rule.frontmatter.description.replace(/"/g, '\\"')
        lines.push(`description: "${escaped}"`)
    }
    if (rule.frontmatter.alwaysApply === true) {
        lines.push('alwaysApply: true')
    } else {
        if (rule.frontmatter.applyTo) {
            const quoted = rule.frontmatter.applyTo
                .map((g) => `"${g}"`)
                .join(', ')
            lines.push(`globs: [${quoted}]`)
        }
        lines.push('alwaysApply: false')
    }
    lines.push('---', '', rule.body.trimEnd(), '')

    return {
        outPath: rule.relPath.replace(/\.md$/, '.mdc'),
        content: lines.join('\n'),
    }
}
