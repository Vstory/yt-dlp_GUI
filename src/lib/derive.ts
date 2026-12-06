import type { ManagedKey, OptionValue } from './options'

/**
 * The panel's own controls that have no yt-dlp counterpart: they exist only to be translated into
 * the keys below. Keeping them apart from `YtdlpOptions` is what lets `apply` be a pure function
 * with no idea where the state came from.
 */
export type Content = 'both' | 'audio' | 'video'
export type RetryMode = 'off' | 'fixed' | 'linear' | 'exp'
export type SponsorMode = 'off' | 'remove' | 'mark'

export interface Derived {
  content: Content
  /** Empty string means "no cap". A string because it round-trips through a `<select>`. */
  maxHeight: string
  /** A hand-written `-f`; when set it beats `content` and `maxHeight`. */
  formatExpr: string
  retryMode: RetryMode
  retryStart: string
  retryEnd: string
  sleepMin: string
  sleepMax: string
  sponsorMode: SponsorMode
  /** Empty means SponsorBlock's own `default`, which is `all,-filler`. */
  sponsorCategories: string[]
}

export const defaults: Derived = {
  content: 'both',
  maxHeight: '',
  formatExpr: '',
  retryMode: 'off',
  retryStart: '1',
  retryEnd: '20',
  sleepMin: '',
  sleepMax: '',
  sponsorMode: 'off',
  sponsorCategories: [],
}

export const heights = ['2160', '1440', '1080', '720', '480']

/** https://github.com/yt-dlp/yt-dlp#sponsorblock-options — `default` is `all,-filler`, not all. */
export const sponsorCategories = [
  'sponsor',
  'intro',
  'outro',
  'selfpromo',
  'preview',
  'filler',
  'interaction',
  'music_offtopic',
  'poi_highlight',
]

/** Table from §3.1: three inputs become one `-f`, and `-x` follows "audio only". */
function formatOf(state: Derived): string | null {
  const custom = state.formatExpr.trim()
  if (custom !== '') return custom
  const cap = state.maxHeight
  switch (state.content) {
    case 'audio':
      return 'ba/b'
    case 'video':
      return cap === '' ? 'bv*' : `bv*[height<=${cap}]`
    default:
      // No cap and no custom expression: leave `-f` out entirely and take yt-dlp's default.
      return cap === '' ? null : `bv*[height<=${cap}]+ba/b[height<=${cap}]`
  }
}

function retryOf(state: Derived): string | null {
  const start = state.retryStart.trim()
  if (state.retryMode === 'off' || start === '') return null
  if (state.retryMode === 'fixed') return start
  const end = state.retryEnd.trim()
  return `${state.retryMode}=${end === '' ? start : `${start}:${end}`}`
}

function sponsorOf(state: Derived): { key: ManagedKey; value: string } | null {
  if (state.sponsorMode === 'off') return null
  const picked = state.sponsorCategories.filter((name) => sponsorCategories.includes(name))
  return {
    key: state.sponsorMode === 'remove' ? '--sponsorblock-remove' : '--sponsorblock-mark',
    value: picked.length === 0 ? 'default' : picked.join(','),
  }
}

/**
 * The derived state in its yt-dlp spelling. Keys the state does not produce are simply absent, so
 * the caller has to drop every `derivedKeys` entry before merging — that is what makes "switch it
 * off" actually remove the line instead of leaving the last value behind.
 */
export function apply(state: Derived): Partial<Record<ManagedKey, OptionValue>> {
  const out: Partial<Record<ManagedKey, OptionValue>> = {}
  const format = formatOf(state)
  if (format !== null) out['-f'] = format
  if (state.content === 'audio') out['-x'] = true

  const retry = retryOf(state)
  if (retry !== null) out['--retry-sleep'] = retry

  const min = state.sleepMin.trim()
  if (min !== '') {
    out['--sleep-interval'] = min
    const max = state.sleepMax.trim()
    if (max !== '') out['--max-sleep-interval'] = max
  }

  const sponsor = sponsorOf(state)
  if (sponsor !== null) out[sponsor.key] = sponsor.value
  return out
}

function text(value: OptionValue | undefined): string {
  return typeof value === 'string' ? value.trim() : ''
}

/** Only the five shapes `formatOf` can produce; anything else is the user's own expression. */
function parseFormat(expr: string): Pick<Derived, 'content' | 'maxHeight'> | null {
  if (expr === 'ba/b') return { content: 'audio', maxHeight: '' }
  if (expr === 'bv*') return { content: 'video', maxHeight: '' }
  const video = /^bv\*\[height<=(\d+)]$/.exec(expr)
  if (video) return { content: 'video', maxHeight: video[1] }
  const both = /^bv\*\[height<=(\d+)]\+ba\/b\[height<=\1]$/.exec(expr)
  if (both) return { content: 'both', maxHeight: both[1] }
  return null
}

/**
 * The inverse of `apply`, for values that did not come from this panel: an imported config, or a
 * first run after the derived state was never stored. Unknown spellings are kept verbatim in
 * `formatExpr` rather than dropped, so importing a hand-tuned `-f` does not silently lose it.
 */
export function fromOptions(options: Partial<Record<ManagedKey, OptionValue>>): Partial<Derived> {
  const out: Partial<Derived> = {}

  const format = text(options['-f'])
  if (format !== '') {
    const parsed = parseFormat(format)
    if (parsed) Object.assign(out, parsed)
    else out.formatExpr = format
  }
  if (options['-x'] === true) out.content = 'audio'

  const retry = text(options['--retry-sleep'])
  if (retry !== '') {
    const match = /^(linear|exp)=([^:]+)(?::(.+))?$/.exec(retry)
    if (match) {
      out.retryMode = match[1] as RetryMode
      out.retryStart = match[2]
      if (match[3]) out.retryEnd = match[3]
    } else {
      out.retryMode = 'fixed'
      out.retryStart = retry
    }
  }

  const min = text(options['--sleep-interval'])
  if (min !== '') {
    out.sleepMin = min
    out.sleepMax = text(options['--max-sleep-interval'])
  }

  const remove = text(options['--sponsorblock-remove'])
  const mark = text(options['--sponsorblock-mark'])
  if (remove !== '' || mark !== '') {
    const value = remove !== '' ? remove : mark
    out.sponsorMode = remove !== '' ? 'remove' : 'mark'
    // `all,-filler` and friends collapse to `default`, which is the same set.
    out.sponsorCategories =
      value === 'default'
        ? []
        : value.split(',').filter((name) => sponsorCategories.includes(name))
  }

  return out
}

/** A derived row is inert when the user's own `-f` has taken the decision away from it. */
export function heightDisabled(state: Derived): boolean {
  return state.formatExpr.trim() !== '' || state.content === 'audio'
}
