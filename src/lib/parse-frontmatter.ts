import matter from 'gray-matter'

export type FrontmatterResult =
    | { content: string; data: Record<string, unknown>; ok: true }
    | { ok: false; reason: string }

// gray-matter throws on YAML it can't parse — an unquoted description holding
// a `: ` is enough, and the agency agents are copied from an upstream repo.
// Callers turn a failure into "not convertible" rather than letting one bad
// file take the whole build down.
export function parseFrontmatter(mdContent: string): FrontmatterResult {
    try {
        const { data, content } = matter(mdContent)
        return { ok: true, data, content }
    } catch (error) {
        const message = error instanceof Error ? error.message : String(error)
        // YAMLException appends a source snippet; the first line is the reason.
        return { ok: false, reason: message.split('\n')[0] ?? message }
    }
}
