import { basename } from 'node:path'
import { ecosystemMarker } from './ecosystems'
import type { ParsedRule } from './parse'

export interface RouterPaths {
    harnesses: { name: string; rulesDir: string }[]
    localDir: string
}

function toTitle(relPath: string): string {
    const name = basename(relPath, '.md')
    return name
        .split('-')
        .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
        .join(' ')
}

function marker(rule: ParsedRule): string {
    return rule.frontmatter.ecosystem
        ? ` ${ecosystemMarker(rule.frontmatter.ecosystem)}`
        : ''
}

function describe(rule: ParsedRule): string {
    return rule.frontmatter.description ?? toTitle(rule.relPath)
}

// OpenCode, Codex, and Zed share this one router as their project-instruction
// entry point for their nested rule trees. This router teaches the model to
// lazy-load individual files instead of stuffing every rule into one
// always-loaded AGENTS.md.
export function emitRouter(rules: ParsedRule[], paths: RouterPaths): string {
    const rulePath = (rule: ParsedRule) => `<rules>/${rule.relPath}`
    const sorted = [...rules].sort((a, b) => a.relPath.localeCompare(b.relPath))
    const always = sorted.filter((r) => r.frontmatter.alwaysApply === true)
    const scoped = sorted.filter(
        (r) => r.frontmatter.applyTo && r.frontmatter.applyTo.length > 0
    )
    const manual = sorted.filter(
        (r) => !always.includes(r) && !scoped.includes(r)
    )

    const sections: string[] = [
        '# Ekko Agent Instructions',
        '',
        'Use the rule directory for your harness wherever this router says `<rules>`:',
        ...paths.harnesses.map(
            ({ name, rulesDir }) => `- ${name} → \`${rulesDir}/\``
        ),
        'Cursor and Copilot: your rules load natively; ignore this file.',
        'Read each listed rule from your own harness directory.',
        '',
        `\`${paths.localDir}/\` is this repository's own layer: rules specific to`,
        'this repo, not shipped by the router, and they win over any file listed below',
        'on conflict. Read everything under it at the start of every session.',
        '',
        'CRITICAL: rule files are not preloaded. Load one only',
        "when it's relevant to the task at hand — never load the whole directory up",
        'front. Once loaded, treat its contents as mandatory instructions for that',
        'work, not a suggestion.',
        '',
        'Skills and sub-agents need no routing. `atlas install` installs them in your',
        'home folder: `~/.agents/skills/`, `~/.codex/agents/`, `~/.config/opencode/agents/`.',
        '',
    ]

    if (always.length > 0) {
        sections.push('## Read these first, every session', '')
        for (const rule of always) {
            sections.push(
                `- \`${rulePath(rule)}\` — ${describe(rule)}${marker(rule)}`
            )
        }
        sections.push('')
    }

    if (scoped.length > 0) {
        sections.push(
            '## Load on demand, by file glob',
            '',
            'Before editing a file matching a pattern below, read the paired rule',
            'file first.',
            '',
            '| Applies to | Rule file |',
            '| --- | --- |'
        )
        for (const rule of scoped) {
            const globs = (rule.frontmatter.applyTo ?? [])
                .map((g) => `\`${g}\``)
                .join(', ')
            sections.push(`| ${globs} | \`${rulePath(rule)}\`${marker(rule)} |`)
        }
        sections.push('')
    }

    if (manual.length > 0) {
        sections.push(
            '## Everything else',
            '',
            "These don't declare a glob or always-apply scope — skim the one-line",
            'purpose below and load whichever is relevant to the task:',
            ''
        )
        for (const rule of manual) {
            sections.push(
                `- \`${rulePath(rule)}\` — ${describe(rule)}${marker(rule)}`
            )
        }
        sections.push('')
    }

    return `${sections.join('\n')}\n`
}
