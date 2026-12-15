import type { ParsedRule } from './parse'

export function emitShared(rule: ParsedRule): {
    outPath: string
    content: string
} {
    const body = rule.body.endsWith('\n') ? rule.body : `${rule.body}\n`
    return { outPath: rule.relPath, content: body }
}
