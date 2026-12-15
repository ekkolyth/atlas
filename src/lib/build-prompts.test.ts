import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import matter from 'gray-matter'
import { describe, expect, it, vi } from 'vitest'
import { buildPrompts } from './build-prompts'

function fixtureContent(): string {
    return mkdtempSync(join(tmpdir(), 'build-prompts-content-'))
}

function outDir(): string {
    return mkdtempSync(join(tmpdir(), 'build-prompts-out-'))
}

describe('buildPrompts', () => {
    it('emits web:true skills as-is', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'web-skill'), { recursive: true })
        writeFileSync(
            join(content, 'web-skill', 'SKILL.md'),
            '---\nname: web-skill\ndescription: a web skill\nweb: true\n---\n\nbody text\n'
        )
        const out = outDir()

        const result = buildPrompts({ contentDir: content, outDir: out })

        expect(result.emitted).toBe(1)
        const emitted = readFileSync(join(out, 'web-skill.md'), 'utf8')
        expect(matter(emitted).data.name).toBe('web-skill')
    })

    it('SKILL.web.md wins over SKILL.md', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'both-skill'), { recursive: true })
        writeFileSync(
            join(content, 'both-skill', 'SKILL.md'),
            '---\nname: both-skill\ndescription: internal\n---\n\ninternal body\n'
        )
        writeFileSync(
            join(content, 'both-skill', 'SKILL.web.md'),
            '---\nname: both-skill\ndescription: web-facing\n---\n\nweb body\n'
        )
        const out = outDir()

        const result = buildPrompts({ contentDir: content, outDir: out })

        expect(result.emitted).toBe(1)
        const emitted = readFileSync(join(out, 'both-skill.md'), 'utf8')
        expect(emitted).toContain('web body')
        expect(emitted).not.toContain('internal body')
    })

    it('skips skills with neither', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'no-web-skill'), { recursive: true })
        writeFileSync(
            join(content, 'no-web-skill', 'SKILL.md'),
            '---\nname: no-web-skill\ndescription: not web-facing\n---\n\nbody\n'
        )
        const out = outDir()

        const result = buildPrompts({ contentDir: content, outDir: out })

        expect(result.emitted).toBe(0)
    })

    it('throws on a malformed SKILL.web.md instead of shipping it', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'broken-skill'), { recursive: true })
        writeFileSync(
            join(content, 'broken-skill', 'SKILL.md'),
            '---\nname: broken-skill\ndescription: internal\n---\n\ninternal body\n'
        )
        writeFileSync(
            join(content, 'broken-skill', 'SKILL.web.md'),
            '---\nname: broken-skill\ntags: [oops\n---\n\nbody\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow()
    })

    it('inlines a whole linked file, minus its frontmatter', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'ref-skill'), { recursive: true })
        writeFileSync(
            join(content, 'ref-skill', 'SKILL.md'),
            '---\nname: ref-skill\ndescription: refs\nweb: true\n---\n\nSchema follows.\n\n[`REFERENCE.md`](REFERENCE.md)\n'
        )
        writeFileSync(
            join(content, 'ref-skill', 'REFERENCE.md'),
            '---\ntitle: schema\n---\n\n# Output schema\n\nthe whole schema\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'ref-skill.md'), 'utf8')
        expect(emitted).toContain('# Output schema')
        expect(emitted).toContain('the whole schema')
        expect(emitted).not.toContain('](REFERENCE.md)')
        expect(emitted).not.toContain('title: schema')
        expect(matter(emitted).data.name).toBe('ref-skill')
    })

    it('inlines only the anchored section of a linked file', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'anchor-skill', 'refs'), { recursive: true })
        writeFileSync(
            join(content, 'anchor-skill', 'SKILL.md'),
            '---\nname: anchor-skill\ndescription: anchors\nweb: true\n---\n\n[route](refs/threads.md#route-each-thread)\n'
        )
        writeFileSync(
            join(content, 'anchor-skill', 'refs', 'threads.md'),
            '# Threads\n\nintro prose\n\n## Route each thread\n\nrouting body\n\n### Sub detail\n\nnested body\n\n## Close each thread\n\nclosing body\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'anchor-skill.md'), 'utf8')
        expect(emitted).toContain('## Route each thread')
        expect(emitted).toContain('routing body')
        expect(emitted).toContain('nested body')
        expect(emitted).not.toContain('intro prose')
        expect(emitted).not.toContain('closing body')
    })

    it('leaves links alone that the reader can still follow', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'keep-skill'), { recursive: true })
        writeFileSync(
            join(content, 'keep-skill', 'SKILL.md'),
            '---\nname: keep-skill\ndescription: keeps\nweb: true\n---\n\n' +
                '[up](https://example.com/a.md) [abs](/docs/a.md) [same](#a-heading) [img](diagram.png)\n\n## A heading\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'keep-skill.md'), 'utf8')
        expect(emitted).toContain('](https://example.com/a.md)')
        expect(emitted).toContain('](/docs/a.md)')
        expect(emitted).toContain('](#a-heading)')
        expect(emitted).toContain('](diagram.png)')
    })

    it('does not recurse, and warns once naming both paths', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'nested-link-skill'), { recursive: true })
        writeFileSync(
            join(content, 'nested-link-skill', 'SKILL.md'),
            '---\nname: nested-link-skill\ndescription: nests\nweb: true\n---\n\n[`ONE.md`](ONE.md)\n'
        )
        writeFileSync(
            join(content, 'nested-link-skill', 'ONE.md'),
            'first level\n\nsee [`TWO.md`](TWO.md) and [`TWO.md`](TWO.md) again\n'
        )
        writeFileSync(
            join(content, 'nested-link-skill', 'TWO.md'),
            'second level\n'
        )
        const out = outDir()
        const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'nested-link-skill.md'), 'utf8')
        expect(emitted).toContain('first level')
        expect(emitted).toContain('](TWO.md)')
        expect(emitted).not.toContain('second level')
        expect(warn).toHaveBeenCalledTimes(1)
        expect(warn.mock.calls[0]?.[0]).toContain('ONE.md')
        expect(warn.mock.calls[0]?.[0]).toContain('TWO.md')
        warn.mockRestore()
    })

    it('throws on a link whose target file is missing', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'dangling-skill'), { recursive: true })
        writeFileSync(
            join(content, 'dangling-skill', 'SKILL.md'),
            '---\nname: dangling-skill\ndescription: dangles\nweb: true\n---\n\n[`GONE.md`](GONE.md)\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow(/GONE\.md/)
    })

    it('throws on a link whose anchor names no heading', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'bad-anchor-skill'), { recursive: true })
        writeFileSync(
            join(content, 'bad-anchor-skill', 'SKILL.md'),
            '---\nname: bad-anchor-skill\ndescription: bad anchor\nweb: true\n---\n\n[x](REF.md#no-such-heading)\n'
        )
        writeFileSync(
            join(content, 'bad-anchor-skill', 'REF.md'),
            '# Real heading\n\nbody\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow(/no-such-heading/)
    })

    it('strips a repo-only block, markers and all, without doubling the gap', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'fence-skill'), { recursive: true })
        writeFileSync(
            join(content, 'fence-skill', 'SKILL.md'),
            '---\nname: fence-skill\ndescription: fences\nweb: true\n---\n\n' +
                'before text\n\n<!-- repo-only -->\n## Shipping\n\nrun the build\n<!-- /repo-only -->\n\nafter text\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'fence-skill.md'), 'utf8')
        expect(emitted).toContain('before text')
        expect(emitted).toContain('after text')
        expect(emitted).not.toContain('## Shipping')
        expect(emitted).not.toContain('run the build')
        expect(emitted).not.toContain('repo-only')
        expect(emitted).toContain('before text\n\nafter text')
    })

    it('discards a link inside a repo-only block instead of inlining it', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'fenced-link-skill'), { recursive: true })
        writeFileSync(
            join(content, 'fenced-link-skill', 'SKILL.md'),
            '---\nname: fenced-link-skill\ndescription: fenced link\nweb: true\n---\n\n' +
                'kept prose\n\n<!-- repo-only -->\n[`BUILD.md`](BUILD.md)\n<!-- /repo-only -->\n'
        )
        writeFileSync(
            join(content, 'fenced-link-skill', 'BUILD.md'),
            '# Build steps\n\nrepo-bound detail\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'fenced-link-skill.md'), 'utf8')
        expect(emitted).toContain('kept prose')
        expect(emitted).not.toContain('repo-bound detail')
        expect(emitted).not.toContain('](BUILD.md)')
    })

    it('strips a repo-only block inside an inlined file', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'target-fence-skill'), { recursive: true })
        writeFileSync(
            join(content, 'target-fence-skill', 'SKILL.md'),
            '---\nname: target-fence-skill\ndescription: target fence\nweb: true\n---\n\n[`REF.md`](REF.md)\n'
        )
        writeFileSync(
            join(content, 'target-fence-skill', 'REF.md'),
            '# Reference\n\nportable rule\n\n<!-- repo-only -->\nlocal-only rule\n<!-- /repo-only -->\n\nlast rule\n'
        )
        const out = outDir()

        buildPrompts({ contentDir: content, outDir: out })

        const emitted = readFileSync(join(out, 'target-fence-skill.md'), 'utf8')
        expect(emitted).toContain('portable rule')
        expect(emitted).toContain('last rule')
        expect(emitted).not.toContain('local-only rule')
        expect(emitted).not.toContain('repo-only')
    })

    it('throws on an unclosed repo-only fence', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'unclosed-skill'), { recursive: true })
        writeFileSync(
            join(content, 'unclosed-skill', 'SKILL.md'),
            '---\nname: unclosed-skill\ndescription: unclosed\nweb: true\n---\n\n<!-- repo-only -->\nswallowed\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow(/unclosed <!-- repo-only -->.*SKILL\.md/s)
    })

    it('throws on a stray closing fence', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'stray-close-skill'), { recursive: true })
        writeFileSync(
            join(content, 'stray-close-skill', 'SKILL.md'),
            '---\nname: stray-close-skill\ndescription: stray\nweb: true\n---\n\nbody\n\n<!-- /repo-only -->\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow(/unmatched <!-- \/repo-only -->/)
    })

    it('throws on a nested repo-only fence', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'nested-fence-skill'), { recursive: true })
        writeFileSync(
            join(content, 'nested-fence-skill', 'SKILL.md'),
            '---\nname: nested-fence-skill\ndescription: nested fence\nweb: true\n---\n\n' +
                '<!-- repo-only -->\nouter\n<!-- repo-only -->\ninner\n<!-- /repo-only -->\n<!-- /repo-only -->\n'
        )
        const out = outDir()

        expect(() =>
            buildPrompts({ contentDir: content, outDir: out })
        ).toThrow(/nested <!-- repo-only -->/)
    })

    it('handles nested skill dirs', () => {
        const content = fixtureContent()
        mkdirSync(join(content, 'group', 'nested-skill'), { recursive: true })
        writeFileSync(
            join(content, 'group', 'nested-skill', 'SKILL.md'),
            '---\nname: nested-skill\ndescription: nested\nweb: true\n---\n\nnested body\n'
        )
        const out = outDir()

        const result = buildPrompts({ contentDir: content, outDir: out })

        expect(result.emitted).toBe(1)
        const emitted = readFileSync(join(out, 'nested-skill.md'), 'utf8')
        expect(emitted).toContain('nested body')
    })
})
