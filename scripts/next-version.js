/**
 * The XTagger version ladder, the same one the Flowstate project uses.
 * The owner's codephrase ("giv it") cuts the next version in order: the last
 * digit goes up by one, each digit is a decimal place rather than semver's
 * unbounded patch, and a full column carries to the left.
 *
 *   1.9.0 -> 1.9.1     1.9.9 -> 2.0.0     2.9.9 -> 3.0.0
 *
 * `node scripts/next-version.js` prints the next version for
 * client/package.json; `--current` prints what is in the file now.
 */
import { readFileSync } from 'node:fs'

export function nextVersion(version) {
  const parts = String(version).trim().split('.')
  if (parts.length !== 3 || !parts.every((part) => /^[0-9]$/.test(part))) {
    throw new Error(`Expected a three-digit version such as 1.9.0, got "${version}"`)
  }
  const [major, minor, patch] = parts.map(Number)
  if (patch < 9) return `${major}.${minor}.${patch + 1}`
  if (minor < 9) return `${major}.${minor + 1}.0`
  if (major < 9) return `${major + 1}.0.0`
  throw new Error('The ladder ends at 9.9.9; raise the major by hand')
}

const invokedDirectly = (process.argv[1] ?? '')
  .replace(/\\/g, '/')
  .endsWith('/scripts/next-version.js')

if (invokedDirectly) {
  const pkg = JSON.parse(readFileSync(new URL('../client/package.json', import.meta.url), 'utf8'))
  if (process.argv.includes('--self-test')) {
    const cases = [
      ['1.9.0', '1.9.1'],
      ['1.0.2', '1.0.3'],
      ['1.0.9', '1.1.0'],
      ['1.9.9', '2.0.0'],
      ['2.9.9', '3.0.0'],
    ]
    for (const [from, to] of cases) {
      const got = nextVersion(from)
      if (got !== to) throw new Error(`nextVersion(${from}) = ${got}, expected ${to}`)
    }
    for (const bad of ['1.9.10', '1.9', 'v1.9.0', '9.9.9']) {
      let threw = false
      try {
        nextVersion(bad)
      } catch (e) {
        threw = true
      }
      if (!threw) throw new Error(`nextVersion(${bad}) should throw`)
    }
    console.log('self-test ok')
  } else {
    console.log(process.argv.includes('--current') ? pkg.version : nextVersion(pkg.version))
  }
}
