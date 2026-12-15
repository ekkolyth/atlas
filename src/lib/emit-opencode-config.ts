import type { ParsedRule } from './parse'

export function emitOpencodeConfig(rules: ParsedRule[]): string {
    const instructions = rules
        .filter((rule) => rule.frontmatter.alwaysApply === true)
        .map((rule) => `.opencode/rules/${rule.relPath}`)
        .sort()
    return `${JSON.stringify(
        {
            $schema: 'https://opencode.ai/config.json',
            instructions: ['.agents/rules/local/**/*.md', ...instructions],
        },
        null,
        2
    )}\n`
}
