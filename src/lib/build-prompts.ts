import {
    existsSync,
    mkdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { parseFrontmatter } from './parse-frontmatter'
import { walkSkillsFlat } from './walk-skills'

export interface BuildPromptsOptions {
    contentDir: string
    outDir: string
}

interface PromptSource {
    path: string
    text: string
}

interface PromptCandidate {
    skill?: PromptSource
    web?: PromptSource
}

const FRONTMATTER = /^---\r?\n[\s\S]*?\r?\n---[ \t]*\r?\n/
const HEADING = /^(#{1,6})[ \t]+(.*)$/
const FENCE_OPEN = /^<!--\s*repo-only\s*-->$/
const FENCE_CLOSE = /^<!--\s*\/repo-only\s*-->$/

// Fresh instance per use: a shared /g regex carries lastIndex between a
// replace() and a matchAll() over the same object.
function mdLink(): RegExp {
    return /\[([^\]]*)\]\(([^()\s]+)\)/g
}

// Prompts are read on a surface with no filesystem, so a relative link to a
// sibling .md is a pointer the reader cannot follow. Absolute URLs, non-.md
// targets, and same-file anchors are all still reachable (or harmless) as
// written, so they stay links.
function isInlinable(spec: string): boolean {
    const path = spec.split('#')[0] ?? ''
    if (path === '') return false
    if (path.startsWith('/')) return false
    if (/^[a-z][a-z0-9+.-]*:/i.test(path)) return false
    return path.endsWith('.md')
}

function slugify(heading: string): string {
    return heading
        .trim()
        .toLowerCase()
        .replace(/[^\w\s-]/g, '')
        .replace(/\s+/g, '-')
}

// The named heading plus everything under it, up to the next heading of the
// same or higher level.
function extractSection(body: string, anchor: string): string | undefined {
    const lines = body.split('\n')
    let start = -1
    let depth = 0
    for (const [index, line] of lines.entries()) {
        const heading = HEADING.exec(line)
        if (!heading) continue
        const level = (heading[1] ?? '').length
        if (start === -1) {
            if (slugify(heading[2] ?? '') !== anchor) continue
            start = index
            depth = level
            continue
        }
        if (level <= depth) return lines.slice(start, index).join('\n').trim()
    }
    if (start === -1) return undefined
    return lines.slice(start).join('\n').trim()
}

// A section only a reader with a checkout can act on — build commands, install
// steps — is marked in the source rather than forked into a second file. The
// marker is an HTML comment, so every other surface renders the content
// normally and never shows the fence.
//
// An unclosed fence would swallow the rest of the prompt in silence, which is
// the failure that ships unnoticed, so both halves are required and nesting is
// rejected outright rather than half-handled.
function stripRepoOnly(path: string, text: string): string {
    const lines = text.split('\n')
    const out: string[] = []
    let openLine = -1
    let atSeam = false

    for (const [index, line] of lines.entries()) {
        const trimmed = line.trim()

        if (FENCE_OPEN.test(trimmed)) {
            if (openLine !== -1) {
                throw new Error(
                    `nested <!-- repo-only --> in ${path} at line ${index + 1}: still open from line ${openLine + 1}`
                )
            }
            openLine = index
            continue
        }

        if (FENCE_CLOSE.test(trimmed)) {
            if (openLine === -1) {
                throw new Error(
                    `unmatched <!-- /repo-only --> in ${path} at line ${index + 1}: no open fence`
                )
            }
            openLine = -1
            atSeam = true
            continue
        }

        if (openLine !== -1) continue

        // The blank line above the fence and the one below it would otherwise
        // meet and read as a paragraph break twice over.
        if (atSeam) {
            if (trimmed === '' && (out.at(-1) ?? '').trim() === '') continue
            atSeam = false
        }
        out.push(line)
    }

    if (openLine !== -1) {
        throw new Error(
            `unclosed <!-- repo-only --> in ${path} at line ${openLine + 1}`
        )
    }
    return out.join('\n')
}

// A dangling link is a broken prompt, not a cosmetic flaw — the reader is told
// to consult something that isn't there and has no way to notice. Prompts come
// from content/ only, so the mistake is ours and it fails the build.
function readTarget(sourcePath: string, spec: string): string {
    const [relPath, anchor] = spec.split('#')
    const absPath = resolve(dirname(sourcePath), relPath ?? '')
    if (!existsSync(absPath)) {
        throw new Error(
            `broken link in ${sourcePath}: ${spec} resolves to ${absPath}, which does not exist`
        )
    }
    const parsed = parseFrontmatter(readFileSync(absPath, 'utf8'))
    if (!parsed.ok) {
        throw new Error(
            `malformed frontmatter in ${absPath} (linked from ${sourcePath}): ${parsed.reason}`
        )
    }
    const body = stripRepoOnly(absPath, parsed.content).trim()
    if (!anchor) return body
    const section = extractSection(body, anchor)
    if (section === undefined) {
        throw new Error(
            `broken link in ${sourcePath}: ${spec} names no heading in ${absPath}`
        )
    }
    return section
}

// One level only. Recursing would let a two-line pointer pull in an arbitrary
// tree with nothing in the output to say where any of it came from, so a link
// inside an inlined chunk stays a visible link and says so on the way past.
//
// Fences are stripped before the inlining pass, so a pointer inside a
// repo-only block is discarded rather than resolved — that block is allowed to
// reference material the web build has no reason to read. readTarget strips
// its own result for the mirror case, a fence inside a linked file.
function inlineLinks(source: PromptSource): string {
    const frontmatter = FRONTMATTER.exec(source.text)?.[0] ?? ''
    const body = stripRepoOnly(
        source.path,
        source.text.slice(frontmatter.length)
    )
    const warned = new Set<string>()

    const inlined = body.replace(mdLink(), (whole, _text, spec: string) => {
        if (!isInlinable(spec)) return whole
        const target = readTarget(source.path, spec)
        for (const nested of target.matchAll(mdLink())) {
            const nestedSpec = nested[2] ?? ''
            if (!isInlinable(nestedSpec)) continue
            if (warned.has(nestedSpec)) continue
            warned.add(nestedSpec)
            console.warn(
                `build-prompts: ${source.path} inlines ${spec}, which links to ${nestedSpec} — left as text, not inlined`
            )
        }
        return target
    })

    return frontmatter + inlined
}

// SKILL.web.md always wins when present, regardless of what SKILL.md says —
// its presence is itself the opt-in, no frontmatter flag needed on that file.
//
// Unparseable frontmatter in a content/ skill fails the build, as it does for
// agents in build.ts. The MCP loader re-parses the shipped file at request time and drops
// what it can't read, so letting one through costs a prompt that silently
// never appears rather than an error anyone would notice.
function buildPrompts(opts: BuildPromptsOptions): { emitted: number } {
    rmSync(opts.outDir, { recursive: true, force: true })
    mkdirSync(opts.outDir, { recursive: true })
    if (!existsSync(opts.contentDir)) return { emitted: 0 }

    const bySkill = new Map<string, PromptCandidate>()
    for (const sf of walkSkillsFlat(opts.contentDir)) {
        if (sf.relPath !== 'SKILL.md' && sf.relPath !== 'SKILL.web.md') continue
        const entry = bySkill.get(sf.skillName) ?? {}
        const source = { path: sf.absPath, text: sf.body.toString('utf8') }
        if (sf.relPath === 'SKILL.web.md') entry.web = source
        else entry.skill = source
        bySkill.set(sf.skillName, entry)
    }

    let emitted = 0
    for (const [name, entry] of bySkill) {
        const source = entry.web ?? entry.skill
        if (!source) continue

        const parsed = parseFrontmatter(source.text)
        if (!parsed.ok) {
            throw new Error(
                `malformed frontmatter in ${source.path}: ${parsed.reason}`
            )
        }
        if (!entry.web && parsed.data.web !== true) continue

        writeFileSync(join(opts.outDir, `${name}.md`), inlineLinks(source))
        emitted++
    }
    return { emitted }
}

export { buildPrompts }
