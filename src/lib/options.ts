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
  | '--merge-output-format'
  | '--remux-video'
  | '-S'
  | '--video-multistreams'
  | '--audio-multistreams'
  | '-P'
  | '-o'
  | '--write-thumbnail'
  | '--embed-thumbnail'
  | '--convert-thumbnails'
  | '--embed-metadata'
  | '--no-mtime'
  | '--write-subs'
  | '--sub-langs'
  | '--embed-subs'
  | '--write-info-json'
  | '-k'
  | '--no-overwrites'
  | '--download-archive'
  | '--proxy'
  | '-N'
  | '-r'
  | '-R'
  | '--fragment-retries'
  | '--file-access-retries'
  | '--throttled-rate'
  | '--socket-timeout'
  | '--embed-chapters'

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
  /** Sits behind the group's "Advanced" disclosure; long tail that few downloads need. */
  advanced?: boolean
}

export const rows: Record<ManagedKey, RowSpec> = {
  '-f': { group: 'format', label: 'format', control: { type: 'format' } },
  '-x': { group: 'format', label: 'audioOnly', control: { type: 'switch' } },
  '--audio-format': {
    group: 'format',
    label: 'audioFormat',
    control: {
      type: 'select',
      choices: ['best', 'aac', 'alac', 'flac', 'm4a', 'mp3', 'opus', 'vorbis', 'wav'],
    },
  },
  '--audio-quality': {
    group: 'format',
    label: 'audioQuality',
    control: { type: 'text', placeholder: '0-10' },
  },
  '--merge-output-format': {
    group: 'format',
    label: 'mergeOutputFormat',
    control: { type: 'select', choices: ['mp4', 'mkv', 'webm'] },
  },
  '--remux-video': {
    group: 'format',
    label: 'remuxVideo',
    control: { type: 'select', choices: ['mp4', 'mkv', 'webm'] },
  },
  '-S': {
    group: 'format',
    label: 'formatSort',
    control: { type: 'text', placeholder: 'res:1080,ext:mp4:m4a' },
    advanced: true,
  },
  '--video-multistreams': {
    group: 'format',
    label: 'videoMultistreams',
    control: { type: 'switch' },
    advanced: true,
  },
  '--audio-multistreams': {
    group: 'format',
    label: 'audioMultistreams',
    control: { type: 'switch' },
    advanced: true,
  },

  '-P': { group: 'output', label: 'paths', control: { type: 'text' } },
  '-o': {
    group: 'output',
    label: 'output',
    control: { type: 'text', placeholder: '%(title)s [%(id)s].%(ext)s' },
  },
  '--write-thumbnail': {
    group: 'output',
    label: 'writeThumbnail',
    control: { type: 'switch' },
  },
  '--embed-thumbnail': {
    group: 'output',
    label: 'embedThumbnail',
    control: { type: 'switch' },
  },
  '--embed-metadata': { group: 'output', label: 'embedMetadata', control: { type: 'switch' } },
  '--no-mtime': { group: 'output', label: 'noMtime', control: { type: 'switch' } },
  '--convert-thumbnails': {
    group: 'output',
    label: 'convertThumbnails',
    control: { type: 'select', choices: ['jpg', 'png', 'webp'] },
    advanced: true,
  },
  '--write-info-json': {
    group: 'output',
    label: 'writeInfoJson',
    control: { type: 'switch' },
    advanced: true,
  },
  '--write-subs': {
    group: 'output',
    label: 'writeSubs',
    control: { type: 'switch' },
    advanced: true,
  },
  '--sub-langs': {
    group: 'output',
    label: 'subLangs',
    control: { type: 'text', placeholder: 'en,zh-Hans' },
    advanced: true,
  },
  '--embed-subs': {
    group: 'output',
    label: 'embedSubs',
    control: { type: 'switch' },
    advanced: true,
  },
  '-k': { group: 'output', label: 'keepVideo', control: { type: 'switch' }, advanced: true },
  '--no-overwrites': {
    group: 'output',
    label: 'noOverwrites',
    control: { type: 'switch' },
    advanced: true,
  },
  '--download-archive': {
    group: 'output',
    label: 'downloadArchive',
    control: { type: 'text', placeholder: 'archive.txt' },
    advanced: true,
  },

  '--proxy': {
    group: 'network',
    label: 'proxy',
    control: { type: 'text', placeholder: 'http://127.0.0.1:1080' },
  },
  '-N': { group: 'network', label: 'concurrent', control: { type: 'number', placeholder: '4' } },
  '-r': { group: 'network', label: 'limitRate', control: { type: 'text', placeholder: '5M' } },
  // `--retries` also takes "infinite", so a numeric input would reject a legal value.
  '-R': { group: 'network', label: 'retries', control: { type: 'text', placeholder: '10' } },
  '--fragment-retries': {
    group: 'network',
    label: 'fragmentRetries',
    control: { type: 'text', placeholder: '10' },
  },
  '--file-access-retries': {
    group: 'network',
    label: 'fileAccessRetries',
    control: { type: 'text', placeholder: '3' },
    advanced: true,
  },
  '--throttled-rate': {
    group: 'network',
    label: 'throttledRate',
    control: { type: 'text', placeholder: '100K' },
    advanced: true,
  },
  '--socket-timeout': {
    group: 'network',
    label: 'socketTimeout',
    control: { type: 'text', placeholder: '20' },
    advanced: true,
  },

  '--embed-chapters': {
    group: 'extras',
    label: 'embedChapters',
    control: { type: 'switch' },
  },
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

export function isAdvanced(key: ManagedKey): boolean {
  return rows[key].advanced === true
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
