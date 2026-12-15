import { describe, expect, it } from 'vitest'
import { emitOpencodeConfig } from './emit-opencode-config'

describe('emitOpencodeConfig', () => {
    it('loads the shared local layer and sorted always-apply native rules', () => {
        const config = JSON.parse(
            emitOpencodeConfig([
                {
                    relPath: 'z.md',
                    frontmatter: { alwaysApply: true },
                    body: '',
                },
                { relPath: 'manual.md', frontmatter: {}, body: '' },
                {
                    relPath: 'scoped.md',
                    frontmatter: { applyTo: ['*.ts'] },
                    body: '',
                },
                {
                    relPath: 'a.md',
                    frontmatter: { alwaysApply: true },
                    body: '',
                },
            ])
        )
        expect(config).toEqual({
            $schema: 'https://opencode.ai/config.json',
            instructions: [
                '.agents/rules/local/**/*.md',
                '.opencode/rules/a.md',
                '.opencode/rules/z.md',
            ],
        })
    })
})
