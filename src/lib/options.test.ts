import { describe, expect, it } from 'vitest'
import manifest from '../shared/ytdlpOptions.json'
import { derivedKeys, groups, managedKeys, panel, rows } from './options'
import type { ManagedKey } from './options'

const declared: string[] = manifest.managed.map((entry) => entry.key)

/** Panel order, flattened; derived rows have no key and so do not appear here. */
const shownKeys = (): ManagedKey[] =>
  groups.flatMap((group) => panel[group].flatMap((row) => (row.kind === 'managed' ? [row.key] : [])))

const ownKeys = (): ManagedKey[] => managedKeys.filter((key) => !derivedKeys.includes(key))

describe('manifest, row table and panel order', () => {
  it('describe the same keys', () => {
    expect([...managedKeys].sort()).toEqual([...declared].sort())
  })

  it('keep the manifest order, because that is the order the conf is written in', () => {
    expect(managedKeys).toEqual(declared)
  })

  // The panel used to be a straight projection of the manifest, so the two orders could be compared.
  // Groups reorder it on purpose — subtitles read better next to each other than split around the
  // thumbnail flags — so what still has to hold is that no key is shown twice or dropped.

  it('show every key the derive layer does not own', () => {
    expect(shownKeys().sort()).toEqual(ownKeys().sort())
  })

  it('show every key at most once', () => {
    expect(new Set(shownKeys()).size).toBe(shownKeys().length)
  })

  it('never show a key the derive layer owns', () => {
    for (const key of shownKeys()) expect(derivedKeys).not.toContain(key)
  })

  it('give every panel row a control', () => {
    for (const key of ownKeys()) expect(rows[key].control).toBeDefined()
  })

  it('give every derived key a group, so the import preview can label it', () => {
    for (const key of derivedKeys) expect(rows[key].group).toBeDefined()
  })
})
