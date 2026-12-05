// en.json is the source of truth: every locale must carry exactly the same key set.
import { readdirSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const dir = join(dirname(fileURLToPath(import.meta.url)), '..', 'src', 'locales')
const flatten = (obj, prefix = '') =>
  Object.entries(obj).flatMap(([k, v]) =>
    v && typeof v === 'object' ? flatten(v, `${prefix}${k}.`) : [`${prefix}${k}`],
  )

const load = (file) => flatten(JSON.parse(readFileSync(join(dir, file), 'utf8')))
const base = new Set(load('en.json'))
const locales = readdirSync(dir).filter((f) => f.endsWith('.json') && f !== 'en.json')

let failed = false
for (const file of locales) {
  const keys = new Set(load(file))
  const missing = [...base].filter((k) => !keys.has(k))
  const extra = [...keys].filter((k) => !base.has(k))
  for (const k of missing) { console.error(`${file}: missing key ${k}`); failed = true }
  for (const k of extra) { console.error(`${file}: unused key ${k}`); failed = true }
}
if (failed) process.exit(1)
console.log(`locales ok: ${base.size} keys × ${locales.length + 1} files`)
