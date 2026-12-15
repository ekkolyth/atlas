import type { ParsedRule } from './parse'

export function emitCopilot(rule: ParsedRule): {
    outPath: string
    content: string
} {
    const flatName = rule.relPath
        .replace(/\//g, '-')
        .replace(/\.md$/, '.instructions.md')

    let applyTo: string | undefined
    if (rule.frontmatter.alwaysApply === true) applyTo = '**'
    else if (rule.frontmatter.applyTo)
        applyTo = rule.frontmatter.applyTo.join(',')

    const body = rule.body.endsWith('\n') ? rule.body : `${rule.body}\n`
    const content = applyTo
        ? `---\napplyTo: '${applyTo}'\n---\n\n${body}`
        : body

    return { outPath: flatName, content }
}
