import { describe, expect, it } from 'vitest'
import samples from '../shared/validateSamples.json'
import { parseRule, validate } from './validate'

/**
 * One set of cases, two implementations: `src-tauri/tests/option_validate.rs` reads this very file
 * with `include_str!`. Half of the rules depend on the platform, so the JSON records both answers —
 * that is what keeps `validate.ts` and the Rust re-check from drifting apart.
 */
interface Sample {
  check: string | null
  value: string
  windows: string | null
  posix: string | null
  note?: string
}

const rows = samples as Sample[]

describe('the shared samples', () => {
  it('covers every rule the manifest can name', () => {
    const named = new Set(rows.map((row) => (row.check ?? 'free').split(':')[0]))
    for (const id of ['free', 'enum', 'enumlist', 'enumrules', 'int', 'num', 'quality', 'rate', 'retries', 'sleep', 'proxy', 'path', 'template', 'langs', 'sponsor', 'runtime', 'remote']) {
      expect(named.has(id)).toBe(true)
    }
  })

  it.each(rows)('$check on "$value"', (row: Sample) => {
    const rule = parseRule(row.check ?? undefined)
    expect(validate(row.value, rule, 'windows')?.rule ?? null).toBe(row.windows)
    expect(validate(row.value, rule, 'posix')?.rule ?? null).toBe(row.posix)
  })
})
