#!/usr/bin/env bun

// changesets only versions package.json; the binary reports and is tagged by
// the Cargo version, so the two have to move together in the same commit

const cliDir = 'cli'

function isRecord(value: unknown): value is Record<string, unknown> {
    return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function manifestVersion(value: unknown): string {
    if (!isRecord(value) || typeof value.version !== 'string') {
        throw new Error('package.json needs a version')
    }
    return value.version
}

// only the [package] table — a dependency table can carry its own version key
function syncCargoToml(cargoToml: string, version: string): string {
    const pattern = /(^\[package\]\n(?:(?!\[)[^\n]*\n)*?)version = "[^"]*"/m
    if (!pattern.test(cargoToml)) {
        throw new Error(`${cliDir}/Cargo.toml has no [package] version`)
    }
    return cargoToml.replace(pattern, `$1version = "${version}"`)
}

function syncCargoLock(cargoLock: string, version: string): string {
    const pattern = /(\nname = "atlas-cli"\n)version = "[^"]*"/
    if (!pattern.test(cargoLock)) {
        throw new Error(`${cliDir}/Cargo.lock has no atlas-cli entry`)
    }
    return cargoLock.replace(pattern, `$1version = "${version}"`)
}

async function main(): Promise<void> {
    const version = manifestVersion(await Bun.file('package.json').json())
    const tomlPath = `${cliDir}/Cargo.toml`
    const lockPath = `${cliDir}/Cargo.lock`
    await Bun.write(
        tomlPath,
        syncCargoToml(await Bun.file(tomlPath).text(), version)
    )
    await Bun.write(
        lockPath,
        syncCargoLock(await Bun.file(lockPath).text(), version)
    )
    console.log(`synced ${cliDir} Cargo version to ${version}`)
}

if (import.meta.main) await main()

export { manifestVersion, syncCargoLock, syncCargoToml }
