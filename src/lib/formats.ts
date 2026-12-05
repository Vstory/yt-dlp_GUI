import type { FormatInfo } from '../types'

export interface Preset {
  key: string
  labelKey: string
  height?: number
  formatArg: string
  audioOnly: boolean
}

/** `-f` expressions for the presets; the raw branch passes the `format_id` straight through. */
export const PRESETS: Preset[] = [
  { key: 'best', labelKey: 'format.best', formatArg: 'bv*+ba/b', audioOnly: false },
  { key: 'audio', labelKey: 'format.audioOnly', formatArg: 'ba/b', audioOnly: true },
  { key: '1080', labelKey: 'format.upTo', height: 1080, formatArg: 'bv*[height<=1080]+ba/b[height<=1080]', audioOnly: false },
  { key: '720', labelKey: 'format.upTo', height: 720, formatArg: 'bv*[height<=720]+ba/b[height<=720]', audioOnly: false },
]

export function resolveChoice(key: string, _formats: FormatInfo[]): { formatArg: string; audioOnly: boolean } {
  const preset = PRESETS.find((p) => p.key === key)
  if (preset) return { formatArg: preset.formatArg, audioOnly: preset.audioOnly }
  return { formatArg: key, audioOnly: false }
}
