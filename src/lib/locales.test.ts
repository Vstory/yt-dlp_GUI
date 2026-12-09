import { describe, expect, it } from 'vitest'
import { createI18n } from 'vue-i18n'
import en from '../locales/en.json'
import zhCN from '../locales/zh-CN.json'

type Node = Record<string, unknown>

function leaves(value: unknown, prefix = ''): [string, string][] {
  if (typeof value === 'string') return [[prefix, value]]
  if (value && typeof value === 'object') {
    return Object.entries(value as Node).flatMap(([key, child]) =>
      leaves(child, prefix ? `${prefix}.${key}` : key),
    )
  }
  return []
}

/**
 * vue-i18n compiles every message before using it: `@` starts a linked message and `|` splits
 * plurals, and a message that trips either one throws where it is rendered — taking the whole panel
 * with it. yt-dlp's own help text carries both (`user:pass@host`), so the check belongs on the
 * locale files rather than on whoever remembers to escape.
 */
describe('locale messages', () => {
  for (const [locale, messages] of [
    ['en', en],
    ['zh-CN', zhCN],
  ] as const) {
    it(`${locale} compiles every message`, () => {
      const i18n = createI18n({ legacy: false, locale, messages: { [locale]: messages } })
      const broken: string[] = []
      for (const [key] of leaves(messages)) {
        try {
          i18n.global.t(key, {})
        } catch (err) {
          broken.push(`${key}: ${(err as Error).message.split('\n')[0]}`)
        }
      }
      expect(broken).toEqual([])
    })
  }
})
