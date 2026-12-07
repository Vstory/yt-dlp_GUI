import { describe, expect, it } from 'vitest'
import { readGuiLevel, readYtdlpLevel, writeGuiLevel, writeYtdlpLevel } from './logLevels'

function fake(initial: Record<string, string> = {}) {
  const store = new Map(Object.entries(initial))
  return {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, value: string) => void store.set(key, value),
    dump: () => Object.fromEntries(store),
  }
}

describe('GUI level', () => {
  it('starts at info when nothing was ever stored', () => {
    expect(readGuiLevel(fake())).toBe('info')
  })

  it('reads back what was written', () => {
    const storage = fake()
    writeGuiLevel('warn', storage)
    expect(readGuiLevel(storage)).toBe('warn')
  })

  /** The two-position switch of alpha.16 and earlier. */
  it('turns the old debug switch into the debug step', () => {
    expect(readGuiLevel(fake({ logDebug: '1' }))).toBe('debug')
    expect(readGuiLevel(fake({ logDebug: '0' }))).toBe('info')
  })

  it('clears the old key so a downgrade cannot resurrect it', () => {
    const storage = fake({ logDebug: '1' })
    writeGuiLevel('error', storage)
    expect(storage.dump().logDebug).toBe('')
  })

  it('ignores a value this build does not know', () => {
    expect(readGuiLevel(fake({ logLevel: 'verbose' }))).toBe('info')
  })
})

describe('yt-dlp level', () => {
  it('starts at info, which is what yt-dlp does on its own', () => {
    expect(readYtdlpLevel(fake())).toBe('info')
  })

  it('reads back what was written', () => {
    const storage = fake()
    writeYtdlpLevel('debug', storage)
    expect(readYtdlpLevel(storage)).toBe('debug')
  })
})
