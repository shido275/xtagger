/**
 * Writes one version into every file in XTagger that carries the version.
 *
 *   node scripts/set-version.js next   # the next rung of the Flowstate ladder
 *   node scripts/set-version.js 1.9.1  # an exact version
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import path from 'node:path'
import { nextVersion } from './next-version.js'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const arg = process.argv[2]
if (!arg) {
  console.error('Usage: node scripts/set-version.js <next|version>')
  process.exit(1)
}

const packageJson = path.join(root, 'client/package.json')
const current = JSON.parse(readFileSync(packageJson, 'utf8')).version
const version = arg === 'next' ? nextVersion(current) : arg
if (!/^[0-9]\.[0-9]\.[0-9]$/.test(version)) {
  console.error(`"${version}" is not a version in the ladder (such as 1.9.1)`)
  process.exit(1)
}

function edit(rel, change) {
  const file = path.join(root, rel)
  const before = readFileSync(file, 'utf8')
  const after = change(before)
  if (after === before) {
    console.log(`  ${rel} (unchanged)`)
    return
  }
  writeFileSync(file, after)
  console.log(`  ${rel}`)
}

console.log(`Setting XTagger version to ${version} (was ${current})`)

edit('client/package.json', (s) =>
  s.replace(/("version"\s*:\s*")[^"]+(")/, `$1${version}$2`))

for (const rel of [
  'crates/onetagger/Cargo.toml',
  'crates/onetagger-cli/Cargo.toml',
  'crates/onetagger-shared/Cargo.toml',
]) {
  edit(rel, (s) => {
    if (!/^version = "[^"]+"/m.test(s)) throw new Error(`No package version in ${rel}`)
    return s.replace(/^version = "[^"]+"/gm, `version = "${version}"`)
  })
}

edit('Cargo.lock', (s) =>
  s.replace(/(name = "(?:xtagger|xtagger-cli|onetagger-shared)"\nversion = ")[^"]+(")/g, `$1${version}$2`))

edit('assets/installer.nsi', (s) =>
  s
    .replace(/(!define PRODUCT_VERSION ")[^"]+(")/, `$1${version}.0$2`)
    .replace(/(!define SETUP_VERSION )[^\s]+/, `$1${version}.0`))

// The iOS project carries defaults for local Xcode builds; the release workflow
// stamps the same two values in with MARKETING_VERSION and CURRENT_PROJECT_VERSION.
const [major, minor, patch] = version.split('.').map(Number)
edit('client/ios/App/App.xcodeproj/project.pbxproj', (s) =>
  s
    .replace(/MARKETING_VERSION = [^;]+;/g, `MARKETING_VERSION = ${version};`)
    .replace(/CURRENT_PROJECT_VERSION = [^;]+;/g, `CURRENT_PROJECT_VERSION = ${major * 10000 + minor * 100 + patch};`))
