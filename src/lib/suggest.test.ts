import { describe, expect, it } from 'vitest'
import manifest from '../shared/ytdlpOptions.json'
import { parseRule, validate } from './validate'

/**
 * A chip is a value the panel itself hands out, so it must never be one its own rule refuses —
 * otherwise the very first click paints a row red.
 */
interface Entry {
  key: string
  check?: string
  suggest?: string[]
}

const entries = (manifest as { managed: Entry[] }).managed
const withChips = entries.filter((entry) => entry.suggest !== undefined)

describe('suggested values', () => {
  it('are offered on a useful share of the panel', () => {
    // The design lists 20 keys; the count is asserted so a lost `suggest` is a red test.
    expect(withChips.length).toBeGreaterThanOrEqual(20)
  })

  it('never repeat a value inside one key', () => {
    for (const entry of withChips) {
      const values = entry.suggest as string[]
      expect(new Set(values).size, entry.key).toBe(values.length)
    }
  })

  it('are neither empty nor padded', () => {
    for (const entry of withChips) {
      for (const value of entry.suggest as string[]) {
        expect(value, entry.key).toBe(value.trim())
        expect(value.length, entry.key).toBeGreaterThan(0)
      }
    }
  })

  for (const entry of withChips) {
    describe(entry.key, () => {
      it.each(entry.suggest as string[])('"%s" passes its own check', (value) => {
        const rule = parseRule(entry.check)
        // Both platforms: a suggestion must be legal wherever the app runs.
        expect(validate(value, rule, 'windows')).toBeNull()
        expect(validate(value, rule, 'posix')).toBeNull()
      })
    })
  }
})
