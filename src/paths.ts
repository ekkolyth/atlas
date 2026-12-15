import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const srcDir = dirname(fileURLToPath(import.meta.url))
export const pkgRoot = resolve(srcDir, '..')

export const distRoot = resolve(pkgRoot, 'dist')
export const rulesRoot = resolve(distRoot, 'rules')
export const skillsRoot = resolve(distRoot, 'skills')
export const agentsRoot = resolve(distRoot, 'agents')
export const promptsRoot = resolve(distRoot, 'prompts')
export const opencodeCommandsRoot = resolve(distRoot, 'commands-opencode')

export const contentRoot = resolve(pkgRoot, 'content')
