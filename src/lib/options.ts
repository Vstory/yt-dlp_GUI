import manifest from '../shared/ytdlpOptions.json'

/**
 * The keys the GUI writes, mirroring `src/shared/ytdlpOptions.json`. Typed by hand so a row without
 * a control is a compile error; the manifest is checked against this list at startup in dev.
 */
export type ManagedKey =
  | '-f'
  | '-x'
  | '--audio-format'
  | '--audio-quality'
  | '-P'
  | '-o'
  | '--proxy'
  | '-N'
  | '-r'
  | '--write-subs'
  | '--sub-langs'
  | '--embed-subs'
  | '--embed-thumbnail'
  | '--embed-metadata'
  | '--write-thumbnail'
  | '--no-mtime'

export type OptionValue = string | boolean
export type YtdlpOptions = Partial<Record<ManagedKey, OptionValue>>

export type Group = 'format' | 'output' | 'network' | 'extras'

export const groups: Group[] = ['format', 'output', 'network', 'extras']

export type Control =
  | { type: 'switch' }
  | { type: 'select'; choices: string[] }
  | { type: 'text'; placeholder?: string }
  | { type: 'number'; placeholder?: string }
  | { type: 'format' }

export interface RowSpec {
  group: Group
  /** Suffix of the `config.opt.*` translation key. */
  label: string
  control: Control
}

export const rows: Record<ManagedKey, RowSpec> = {
  '-f': { group: 'format', label: 'format', control: { type: 'format' } },
  '-x': { group: 'format', label: 'audioOnly', control: { type: 'switch' } },
  '--audio-format': {
    group: 'format',
    label: 'audioFormat',
    control: { type: 'select', choices: ['best', 'mp3', 'm4a', 'opus', 'flac', 'wav'] },
  },
  '--audio-quality': {
    group: 'format',
    label: 'audioQuality',
    control: { type: 'text', placeholder: '0-10' },
  },
  '-P': { group: 'output', label: 'paths', control: { type: 'text' } },
  '-o': {
    group: 'output',
    label: 'output',
    control: { type: 'text', placeholder: '%(title)s [%(id)s].%(ext)s' },
  },
  '--no-mtime': { group: 'output', label: 'noMtime', control: { type: 'switch' } },
  '--proxy': {
    group: 'network',
    label: 'proxy',
    control: { type: 'text', placeholder: 'http://127.0.0.1:1080' },
  },
  '-N': { group: 'network', label: 'concurrent', control: { type: 'number', placeholder: '4' } },
  '-r': { group: 'network', label: 'limitRate', control: { type: 'text', placeholder: '5M' } },
  '--write-subs': { group: 'extras', label: 'writeSubs', control: { type: 'switch' } },
  '--sub-langs': { group: 'extras', label: 'subLangs', control: { type: 'text', placeholder: 'en,zh-Hans' } },
  '--embed-subs': { group: 'extras', label: 'embedSubs', control: { type: 'switch' } },
  '--embed-thumbnail': { group: 'extras', label: 'embedThumbnail', control: { type: 'switch' } },
  '--embed-metadata': { group: 'extras', label: 'embedMetadata', control: { type: 'switch' } },
  '--write-thumbnail': { group: 'extras', label: 'writeThumbnail', control: { type: 'switch' } },
}

export const managedKeys = Object.keys(rows) as ManagedKey[]

/** A `-f` preset, or `null` for "leave it to yt-dlp". Anything else is a custom expression. */
export const formatPresets: { value: string | null; label: string }[] = [
  { value: null, label: 'default' },
  { value: 'bv*[height<=1080]+ba/b', label: 'upTo1080' },
  { value: 'bv*[height<=720]+ba/b', label: 'upTo720' },
]

export function rowsOf(group: Group): ManagedKey[] {
  return managedKeys.filter((key) => rows[key].group === group)
}

export function isSet(value: OptionValue | undefined): boolean {
  return value !== undefined && value !== '' && value !== false
}

// The manifest and this table are two hand-kept lists; a drift between them would show up as a row
// the backend ignores, so say so loudly in dev rather than silently writing nothing.
if (import.meta.env.DEV) {
  const declared = new Set((manifest as { managed: { key: string }[] }).managed.map((m) => m.key))
  for (const key of managedKeys) {
    if (!declared.has(key)) console.warn(`options.ts: ${key} is not in ytdlpOptions.json`)
  }
  for (const key of declared) {
    if (!(key in rows)) console.warn(`options.ts: ${key} has no control`)
  }
}
