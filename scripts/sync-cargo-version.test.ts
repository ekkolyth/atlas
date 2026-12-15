import { readFile } from 'node:fs/promises'
import { describe, expect, test } from 'vitest'
import {
    manifestVersion,
    syncCargoLock,
    syncCargoToml,
} from './sync-cargo-version'

describe('cargo version sync', () => {
    test('sets the package version in the real Cargo.toml', async () => {
        const cargoToml = await readFile('cli/Cargo.toml', 'utf8')
        const synced = syncCargoToml(cargoToml, '9.8.7')
        expect(synced).toMatch(
            /^\[package\]\nname = "atlas-cli"\nversion = "9\.8\.7"\n/
        )
        expect(synced.replace('version = "9.8.7"', '')).toBe(
            cargoToml.replace(/version = "[^"]*"/, '')
        )
    })

    test('leaves dependency versions alone', () => {
        const cargoToml = [
            '[dependencies]',
            'serde = { version = "1" }',
            '',
            '[package]',
            'name = "atlas-cli"',
            'edition = "2021"',
            'version = "0.1.0"',
            '',
        ].join('\n')
        const synced = syncCargoToml(cargoToml, '0.2.0')
        expect(synced).toContain('serde = { version = "1" }')
        expect(synced).toContain('edition = "2021"\nversion = "0.2.0"')
    })

    test('changes only the atlas-cli entry in the real Cargo.lock', async () => {
        const cargoLock = await readFile('cli/Cargo.lock', 'utf8')
        const before = cargoLock.split('\n')
        const changed = syncCargoLock(cargoLock, '9.8.7')
            .split('\n')
            .filter((line, index) => line !== before[index])
        expect(changed).toEqual(['version = "9.8.7"'])
    })

    test('Cargo files already carry the package.json version', async () => {
        const version = manifestVersion(
            JSON.parse(await readFile('package.json', 'utf8'))
        )
        const cargoToml = await readFile('cli/Cargo.toml', 'utf8')
        const cargoLock = await readFile('cli/Cargo.lock', 'utf8')
        expect(syncCargoToml(cargoToml, version)).toBe(cargoToml)
        expect(syncCargoLock(cargoLock, version)).toBe(cargoLock)
    })

    test('fails when Cargo.toml has no package version', () => {
        expect(() =>
            syncCargoToml('[dependencies]\nserde = "1"\n', '1.0.0')
        ).toThrow('cli/Cargo.toml has no [package] version')
    })

    test('fails when the manifest has no version', () => {
        expect(() => manifestVersion({ name: '@ekkolyth/atlas' })).toThrow(
            'package.json needs a version'
        )
    })
})
