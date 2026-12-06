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
  | '--embed-metadata'
  | '--no-mtime'
  | '--convert-thumbnails'
  | '--write-info-json'
  | '--write-subs'
  | '--sub-langs'
  | '--embed-subs'
  | '-k'
  | '--no-overwrites'
  | '--download-archive'
  | '--proxy'
  | '-N'
  | '-r'
  | '-R'
  | '--fragment-retries'
  | '--retry-sleep'
  | '--sleep-interval'
  | '--max-sleep-interval'
  | '--file-access-retries'
  | '--throttled-rate'
  | '--socket-timeout'
  | '--sponsorblock-remove'
  | '--sponsorblock-mark'
  | '--embed-chapters'
  | '--write-auto-subs'
  | '--convert-subs'
  | '--user-agent'
  | '--force-ipv4'
  | '--remote-components'
  | '--js-runtimes'
  | '--ignore-errors'
  | '--break-on-existing'
  | '--break-per-input'
  | '--continue'

export type OptionValue = string | boolean
export type YtdlpOptions = Partial<Record<ManagedKey, OptionValue>>

export type Group = 'format' | 'output' | 'network' | 'extras'

export const groups: Group[] = ['format', 'output', 'network', 'extras']

export type Control =
  | { type: 'switch' }
  | { type: 'select'; choices: string[] }
  | { type: 'text'; placeholder?: string }
  | { type: 'number'; placeholder?: string }

export interface RowSpec {
  group: Group
  /** Suffix of the `config.opt.*` translation key. */
  label: string
  /** Absent on keys only the derive layer writes — they have no row of their own. */
  control?: Control
  /** Sits behind the group's "Advanced" disclosure; long tail that few downloads need. */
  advanced?: boolean
}

/** A panel control with no yt-dlp key of its own; `derive.ts` is what turns it into one. */
export type DerivedField =
  | 'content'
  | 'maxHeight'
  | 'formatExpr'
  | 'retry'
  | 'sleep'
  | 'sponsor'
  | 'categories'

export type PanelRow =
  | { kind: 'managed'; key: ManagedKey }
  | { kind: 'derived'; field: DerivedField }

/**
 * Keys the derive layer owns outright: it writes them from its own state and clears them when that
 * state says "off". Nothing else may set these, which is why none of them has a plain row.
 */
export const derivedKeys: ManagedKey[] = [
  '-f',
  '-x',
  '--retry-sleep',
  '--sleep-interval',
  '--max-sleep-interval',
  '--sponsorblock-remove',
  '--sponsorblock-mark',
]

export const rows: Record<ManagedKey, RowSpec> = {
  '-f': { group: 'format', label: 'formatExpr' },
  '-x': { group: 'format', label: 'audioOnly' },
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
  '--write-auto-subs': {
    group: 'output',
    label: 'writeAutoSubs',
    control: { type: 'switch' },
    advanced: true,
  },
  '--sub-langs': {
    group: 'output',
    label: 'subLangs',
    control: { type: 'text', placeholder: 'en,zh-Hans' },
    advanced: true,
  },
  '--convert-subs': {
    group: 'output',
    label: 'convertSubs',
    control: { type: 'select', choices: ['srt', 'ass', 'vtt', 'lrc', 'best'] },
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
  '--user-agent': {
    group: 'network',
    label: 'userAgent',
    control: { type: 'text', placeholder: 'Mozilla/5.0 …' },
    advanced: true,
  },
  '--force-ipv4': {
    group: 'network',
    label: 'forceIpv4',
    control: { type: 'switch' },
    advanced: true,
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
  '--retry-sleep': { group: 'network', label: 'retrySleep' },
  '--sleep-interval': { group: 'network', label: 'sleepInterval' },
  '--max-sleep-interval': { group: 'network', label: 'maxSleepInterval' },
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

  '--remote-components': {
    group: 'network',
    label: 'remoteComponents',
    control: { type: 'text', placeholder: 'ejs:github' },
    advanced: true,
  },
  '--sponsorblock-remove': { group: 'extras', label: 'sponsorRemove' },
  '--sponsorblock-mark': { group: 'extras', label: 'sponsorMark' },
  '--embed-chapters': {
    group: 'extras',
    label: 'embedChapters',
    control: { type: 'switch' },
  },
  '--js-runtimes': {
    group: 'extras',
    label: 'jsRuntimes',
    control: { type: 'text', placeholder: 'node' },
    advanced: true,
  },
  '--ignore-errors': {
    group: 'extras',
    label: 'ignoreErrors',
    control: { type: 'switch' },
    advanced: true,
  },
  '--break-on-existing': {
    group: 'extras',
    label: 'breakOnExisting',
    control: { type: 'switch' },
    advanced: true,
  },
  '--break-per-input': {
    group: 'extras',
    label: 'breakPerInput',
    control: { type: 'switch' },
    advanced: true,
  },
  '--continue': {
    group: 'extras',
    label: 'continueDownload',
    control: { type: 'switch' },
    advanced: true,
  },
}

const m = (key: ManagedKey): PanelRow => ({ kind: 'managed', key })
const d = (field: DerivedField): PanelRow => ({ kind: 'derived', field })

/**
 * The panel's own order, which is not the same as the manifest's: the derived rows have no key to
 * sort by, and they sit where the user expects them rather than at the end.
 */
export const panel: Record<Group, PanelRow[]> = {
  format: [
    d('content'),
    d('maxHeight'),
    m('--audio-format'),
    m('--audio-quality'),
    d('formatExpr'),
    m('--merge-output-format'),
    m('--remux-video'),
    m('-S'),
    m('--video-multistreams'),
    m('--audio-multistreams'),
  ],
  output: [
    m('-P'),
    m('-o'),
    m('--write-thumbnail'),
    m('--embed-thumbnail'),
    m('--embed-metadata'),
    m('--no-mtime'),
    m('--convert-thumbnails'),
    m('--write-info-json'),
    m('--write-subs'),
    m('--write-auto-subs'),
    m('--sub-langs'),
    m('--convert-subs'),
    m('--embed-subs'),
    m('-k'),
    m('--no-overwrites'),
    m('--download-archive'),
  ],
  network: [
    m('--proxy'),
    m('--user-agent'),
    m('--force-ipv4'),
    m('-N'),
    m('-r'),
    m('-R'),
    m('--fragment-retries'),
    d('retry'),
    d('sleep'),
    m('--file-access-retries'),
    m('--throttled-rate'),
    m('--socket-timeout'),
    m('--remote-components'),
  ],
  extras: [
    d('sponsor'),
    d('categories'),
    m('--embed-chapters'),
    m('--js-runtimes'),
    m('--ignore-errors'),
    m('--break-on-existing'),
    m('--break-per-input'),
    m('--continue'),
  ],
}

/** Every key the conf may contain, in the order it is written. Also the import whitelist. */
export const managedKeys = Object.keys(rows) as ManagedKey[]

export function isSet(value: OptionValue | undefined): boolean {
  return value !== undefined && value !== '' && value !== false
}

export function isAdvanced(key: ManagedKey): boolean {
  return rows[key].advanced === true
}

// Three hand-kept lists now: the manifest, this table, and the panel order. A drift between them
// would show up as a row that writes nothing or a key nobody can reach, so say so in dev.
if (import.meta.env.DEV) {
  const declared = new Set((manifest as { managed: { key: string }[] }).managed.map((x) => x.key))
  for (const key of managedKeys) {
    if (!declared.has(key)) console.warn(`options.ts: ${key} is not in ytdlpOptions.json`)
  }
  for (const key of declared) {
    if (!(key in rows)) console.warn(`options.ts: ${key} has no row`)
  }
  const shown = new Set(panelKeys())
  for (const key of managedKeys) {
    if (!derivedKeys.includes(key) && !shown.has(key)) console.warn(`options.ts: ${key} is not on the panel`)
  }
  for (const key of shown) {
    if (derivedKeys.includes(key)) console.warn(`options.ts: ${key} is derived and must not have a row`)
  }
  const order = managedKeys.filter((key) => !derivedKeys.includes(key))
  if (order.join() !== [...shown].join()) {
    console.warn('options.ts: the panel reorders keys, so the panel and the conf will disagree')
  }
}

function panelKeys(): ManagedKey[] {
  const keys: ManagedKey[] = []
  for (const group of groups) {
    for (const row of panel[group]) {
      if (row.kind === 'managed') keys.push(row.key)
    }
  }
  return keys
}
