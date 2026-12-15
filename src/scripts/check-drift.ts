import { readdirSync, readFileSync, statSync } from 'node:fs'
import { homedir } from 'node:os'
import { join, relative } from 'node:path'
import { emitClaude } from '../lib/emit-claude'
import { parseRule } from '../lib/parse'
import { contentRoot } from '../paths'

const rulesSrcRoot = join(contentRoot, 'rules')
const projectsRoot = join(homedir(), 'Development')

function walk(
    dir: string,
    pred: (name: string) => boolean = (n) => n.endsWith('.md')
): string[] {
    const out: string[] = []
    let names: string[]
    try {
        names = readdirSync(dir)
    } catch {
        return out
    }
    for (const name of names) {
        if (name === '.DS_Store') continue
        const abs = join(dir, name)
        try {
            if (statSync(abs).isDirectory()) out.push(...walk(abs, pred))
            else if (pred(name)) out.push(abs)
        } catch {
            // broken symlink — skip
        }
    }
    return out
}

function readMaybe(abs: string): string | null {
    try {
        return readFileSync(abs, 'utf8')
    } catch {
        return null
    }
}

export interface Report {
    diverged: string[]
    missing: string[]
    project: string
    promotionCandidates: string[]
}

export function check(
    project: string,
    projectRulesRoot: string,
    srcRoot: string = rulesSrcRoot
): Report {
    const report: Report = {
        project,
        diverged: [],
        missing: [],
        promotionCandidates: [],
    }

    const srcFiles = walk(srcRoot).map((abs) => relative(srcRoot, abs))
    const projFiles = walk(projectRulesRoot).map((abs) =>
        relative(projectRulesRoot, abs)
    )

    for (const rel of srcFiles) {
        const projAbs = join(projectRulesRoot, rel)
        const projBody = readMaybe(projAbs)
        if (projBody === null) {
            report.missing.push(rel)
            continue
        }
        // compare against what `atlas init` installs, frontmatter included
        const installed = emitClaude(parseRule(join(srcRoot, rel), srcRoot))
        const normalizedProj = projBody.replace(/\r\n/g, '\n').trimEnd()
        const normalizedSrc = installed.content.replace(/\r\n/g, '\n').trimEnd()
        if (normalizedProj !== normalizedSrc) report.diverged.push(rel)
    }

    for (const rel of projFiles) {
        if (srcFiles.includes(rel)) continue
        if (rel.startsWith('local/')) continue
        report.promotionCandidates.push(rel)
    }

    return report
}

function main(): void {
    let projectDirs: string[]
    try {
        projectDirs = readdirSync(projectsRoot)
    } catch {
        console.error(`cannot read ${projectsRoot}`)
        return
    }

    const reports: Report[] = []
    for (const name of projectDirs) {
        const abs = join(projectsRoot, name)
        const rulesDir = join(abs, '.claude', 'rules')
        try {
            statSync(rulesDir)
        } catch {
            continue
        }
        reports.push(check(name, rulesDir))
    }

    for (const r of reports) {
        if (
            r.diverged.length === 0 &&
            r.missing.length === 0 &&
            r.promotionCandidates.length === 0
        ) {
            console.log(`✓ ${r.project} — clean`)
            continue
        }
        console.log(`\n# ${r.project}`)
        if (r.diverged.length > 0) {
            console.log('  diverged:')
            for (const f of r.diverged) console.log(`    - ${f}`)
        }
        if (r.missing.length > 0) {
            console.log('  missing-in-project:')
            for (const f of r.missing) console.log(`    - ${f}`)
        }
        if (r.promotionCandidates.length > 0) {
            console.log('  candidate-for-promotion (in project, not in atlas):')
            for (const f of r.promotionCandidates) console.log(`    - ${f}`)
        }
    }

    // Compute orphans: content/rules files not consumed by any scanned project
    const srcFiles = walk(rulesSrcRoot).map((abs) =>
        relative(rulesSrcRoot, abs)
    )
    const consumedFiles = new Set<string>()
    for (const r of reports) {
        const projectRulesRoot = join(
            projectsRoot,
            r.project,
            '.claude',
            'rules'
        )
        const projFiles = walk(projectRulesRoot).map((abs) =>
            relative(projectRulesRoot, abs)
        )
        for (const rel of projFiles) {
            if (srcFiles.includes(rel)) consumedFiles.add(rel)
        }
    }
    const orphaned = srcFiles.filter((rel) => !consumedFiles.has(rel))
    if (orphaned.length > 0) {
        console.log('\n# Orphans (in atlas/content/rules, no project consumes)')
        for (const f of orphaned) console.log(`    - ${f}`)
    }

    if (reports.some((r) => r.diverged.length > 0 || r.missing.length > 0)) {
        process.exitCode = 1
    }
}

if (import.meta.main) main()
