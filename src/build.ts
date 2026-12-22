import {
    cpSync,
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from 'node:fs'
import { dirname, join, relative } from 'node:path'
import { agentToCodexToml } from './lib/agent-to-codex-toml'
import { agentToOpencodeMd } from './lib/agent-to-opencode-md'
import { buildOpencodeCommands } from './lib/build-opencode-commands'
import { type BuildEcosystems, emptyByEcosystem } from './lib/ecosystems'
import { emitClaude } from './lib/emit-claude'
import { emitCopilot } from './lib/emit-copilot'
import { emitCursor } from './lib/emit-cursor'
import { emitOpencodeConfig } from './lib/emit-opencode-config'
import { emitRouter } from './lib/emit-router'
import { emitShared } from './lib/emit-shared'
import { type ParsedRule, parseRule } from './lib/parse'
import { parseFrontmatter } from './lib/parse-frontmatter'
import { skillEcosystems, walkSkillsFlat } from './lib/walk-skills'
import {
    agentsRoot,
    contentRoot,
    distRoot,
    opencodeCommandsRoot,
    skillsRoot,
} from './paths'

const rulesSrcRoot = join(contentRoot, 'rules')
const rulesOutRoot = join(distRoot, 'rules')
const memoryBackendArchitectAgent = join(
    'agency',
    'integrations',
    'mcp-memory',
    'backend-architect-with-memory.md'
)

function walk(dir: string): string[] {
    const found: string[] = []
    for (const name of readdirSync(dir).sort()) {
        if (name === '.DS_Store') continue
        const abs = join(dir, name)
        if (statSync(abs).isDirectory()) found.push(...walk(abs))
        else if (name.endsWith('.md')) found.push(abs)
    }
    return found
}

function writeOut(agent: string, relPath: string, content: string): void {
    const abs = join(rulesOutRoot, agent, relPath)
    mkdirSync(dirname(abs), { recursive: true })
    writeFileSync(abs, content, 'utf8')
}

function cleanAgent(agent: string): void {
    rmSync(join(rulesOutRoot, agent), { recursive: true, force: true })
}

interface MalformedAgent {
    reason: string
    rel: string
}

// One top-level directory per agent bundle; dotfiles are not bundles.
function copyAgents(contentDir: string, outDir: string): { copied: number } {
    rmSync(outDir, { recursive: true, force: true })
    mkdirSync(outDir, { recursive: true })
    if (!existsSync(contentDir)) return { copied: 0 }
    let copied = 0
    for (const name of readdirSync(contentDir)) {
        if (name.startsWith('.')) continue
        const abs = join(contentDir, name)
        if (!statSync(abs).isDirectory()) continue
        cpSync(abs, join(outDir, name), { recursive: true })
        copied++
    }
    return { copied }
}

// Frontmatter that gray-matter can't parse. Collected once so both converter
// passes skip the same files and the summary can name them.
function findMalformedAgents(agentsDir: string): MalformedAgent[] {
    if (!existsSync(agentsDir)) return []
    const found: MalformedAgent[] = []
    for (const abs of walk(agentsDir)) {
        const parsed = parseFrontmatter(readFileSync(abs, 'utf-8'))
        if (parsed.ok) continue
        const rel = relative(agentsDir, abs)
        found.push({ rel, reason: parsed.reason })
    }
    return found
}

// Convert every agent MD in agentsRoot to Codex CLI TOML shape at outDir,
// preserving the source dir structure. Non-agent MDs (README, workflow
// docs) are skipped silently.
function buildCodexAgents(
    agentsDir: string,
    outDir: string
): { converted: number; duplicateNames: string[]; skipped: Set<string> } {
    rmSync(outDir, { recursive: true, force: true })
    if (!existsSync(agentsDir)) {
        return { converted: 0, duplicateNames: [], skipped: new Set() }
    }
    mkdirSync(outDir, { recursive: true })
    let converted = 0
    const duplicateNames: string[] = []
    const names = new Map<string, string>()
    const skipped = new Set<string>()
    for (const abs of walk(agentsDir)) {
        const rel = relative(agentsDir, abs)
        const md = readFileSync(abs, 'utf-8')
        const nameSuffix =
            rel === memoryBackendArchitectAgent ? ' (Memory)' : ''
        const result = agentToCodexToml(abs, md, nameSuffix)
        if (!result) continue
        const first = names.get(result.roleName)
        if (first) {
            duplicateNames.push(`${result.roleName} (${rel}; keeping ${first})`)
            skipped.add(rel)
            continue
        }
        names.set(result.roleName, rel)
        const outAbs = join(outDir, rel.replace(/\.md$/, '.toml'))
        mkdirSync(dirname(outAbs), { recursive: true })
        writeFileSync(outAbs, result.toml)
        converted++
    }
    return { converted, duplicateNames, skipped }
}

// Convert every agent MD in agentsRoot to opencode's agent shape at outDir,
// preserving the source dir structure (opencode scans the tree recursively).
// Non-agent MDs are skipped — opencode validates every .md it finds there, so
// a README left in place fails the whole load.
function buildOpencodeAgents(
    agentsDir: string,
    outDir: string,
    malformed: Set<string>,
    duplicates: Set<string>
): { converted: number; skipped: number } {
    rmSync(outDir, { recursive: true, force: true })
    if (!existsSync(agentsDir)) return { converted: 0, skipped: 0 }
    mkdirSync(outDir, { recursive: true })
    let converted = 0
    let skipped = 0
    for (const abs of walk(agentsDir)) {
        const rel = relative(agentsDir, abs)
        if (duplicates.has(rel)) continue
        const result = agentToOpencodeMd(abs, readFileSync(abs, 'utf-8'))
        if (!result) {
            // Malformed files are reported on their own line and counted
            // separately — they must not hide inside the non-agent tally.
            if (!malformed.has(rel)) skipped++
            continue
        }
        const outAbs = join(outDir, rel)
        mkdirSync(dirname(outAbs), { recursive: true })
        writeFileSync(outAbs, result.md)
        converted++
    }
    return { converted, skipped }
}

// Flatten skills to a depth-1 out tree:
//   outDir/<skill>/<rel>
// Same primitive used at MCP-serve time + by the tarball builder.
function buildSkills(opts: { contentDir: string; outDir: string }): {
    copied: number
} {
    rmSync(opts.outDir, { recursive: true, force: true })
    mkdirSync(opts.outDir, { recursive: true })
    const seenSkills = new Set<string>()
    let copied = 0
    if (existsSync(opts.contentDir)) {
        for (const sf of walkSkillsFlat(opts.contentDir)) {
            const out = join(opts.outDir, sf.skillName, sf.relPath)
            mkdirSync(dirname(out), { recursive: true })
            writeFileSync(out, sf.body, { mode: sf.mode })
            seenSkills.add(sf.skillName)
        }
    }
    copied = seenSkills.size
    return { copied }
}

async function main(): Promise<void> {
    const files = walk(rulesSrcRoot)
    const rules: ParsedRule[] = files.map((abs) => parseRule(abs, rulesSrcRoot))

    cleanAgent('claude')
    cleanAgent('cursor')
    cleanAgent('opencode')
    cleanAgent('copilot')
    cleanAgent('codex')
    cleanAgent('zed')

    const membership: BuildEcosystems = {
        rules: {
            claude: emptyByEcosystem(),
            cursor: emptyByEcosystem(),
            opencode: emptyByEcosystem(),
            codex: emptyByEcosystem(),
            copilot: emptyByEcosystem(),
            zed: emptyByEcosystem(),
        },
        skills: emptyByEcosystem(),
    }

    for (const rule of rules) {
        const cursor = emitCursor(rule)
        writeOut('cursor', cursor.outPath, cursor.content)

        const claude = emitClaude(rule)
        writeOut('claude', claude.outPath, claude.content)

        const shared = emitShared(rule)
        writeOut('zed', join('rules', shared.outPath), shared.content)
        // OpenCode, Codex, and Zed each receive one file per rule. Their
        // AGENTS.md routers point at the installed rule directories;
        // nesting the router under rules/ keeps it at the tarball root where
        // each released agent archive expects it.
        writeOut('opencode', join('rules', shared.outPath), shared.content)
        writeOut('codex', join('rules', shared.outPath), shared.content)

        const copilot = emitCopilot(rule)
        writeOut('copilot', copilot.outPath, copilot.content)

        const ecosystem = rule.frontmatter.ecosystem
        if (ecosystem) {
            const sharedPath = join('rules', shared.outPath)
            membership.rules.cursor[ecosystem].push(cursor.outPath)
            membership.rules.claude[ecosystem].push(claude.outPath)
            membership.rules.zed[ecosystem].push(sharedPath)
            membership.rules.opencode[ecosystem].push(sharedPath)
            membership.rules.codex[ecosystem].push(sharedPath)
            membership.rules.copilot[ecosystem].push(copilot.outPath)
        }
    }

    // One router, shared by OpenCode, Codex, and Zed. All three install it to
    // the repo root, so a repo running two of them must get the same bytes
    // from either — last-write-wins is otherwise a silent downgrade.
    const router = emitRouter(rules, {
        harnesses: [
            { name: 'Codex', rulesDir: '.codex/rules' },
            { name: 'OpenCode', rulesDir: '.opencode/rules' },
            { name: 'Zed', rulesDir: '.agents/rules' },
        ],
        localDir: '.agents/rules/local',
    })
    writeOut('opencode', 'AGENTS.md', router)
    writeOut('codex', 'AGENTS.md', router)
    writeOut('zed', 'AGENTS.md', router)
    const opencodeConfig = join(distRoot, 'config', 'opencode.json')
    mkdirSync(dirname(opencodeConfig), { recursive: true })
    writeFileSync(opencodeConfig, emitOpencodeConfig(rules))

    const skills = buildSkills({
        contentDir: join(contentRoot, 'skills'),
        outDir: skillsRoot,
    })

    for (const [name, ecosystem] of skillEcosystems(
        join(contentRoot, 'skills')
    )) {
        membership.skills[ecosystem].push(name)
    }
    writeFileSync(
        join(distRoot, 'ecosystems.json'),
        `${JSON.stringify(membership, null, 2)}\n`
    )

    // opencode's `/name` palette gets one thin command wrapper per skill in
    // the same set buildSkills already flattens for it.
    const opencodeCommands = buildOpencodeCommands({
        contentDir: join(contentRoot, 'skills'),
        outDir: opencodeCommandsRoot,
    })

    const agents = copyAgents(join(contentRoot, 'agents'), agentsRoot)

    const malformed = findMalformedAgents(agentsRoot)
    for (const bad of malformed) {
        console.error(
            `malformed agent frontmatter: ${bad.rel}\n  ${bad.reason}`
        )
    }

    const codexAgents = buildCodexAgents(
        agentsRoot,
        join(distRoot, 'agents-codex')
    )
    const opencodeAgents = buildOpencodeAgents(
        agentsRoot,
        join(distRoot, 'agents-opencode'),
        new Set(malformed.map((bad) => bad.rel)),
        codexAgents.skipped
    )

    for (const duplicate of codexAgents.duplicateNames) {
        console.error(`duplicate agent role name, skipped: ${duplicate}`)
    }

    console.log(
        `built ${rules.length} rules, ${skills.copied} skills, ${agents.copied} agents, ` +
            `${opencodeCommands.emitted} opencode commands ` +
            `(${codexAgents.converted} → codex TOML, ${opencodeAgents.converted} → opencode MD, ` +
            `${opencodeAgents.skipped} non-agents skipped, ${malformed.length} malformed, ` +
            `${codexAgents.duplicateNames.length} duplicate names)`
    )

    if (malformed.length > 0) {
        throw new Error(
            `${malformed.length} agent(s) under content/agents have malformed frontmatter: ` +
                malformed.map((bad) => bad.rel).join(', ')
        )
    }
}

await main()
