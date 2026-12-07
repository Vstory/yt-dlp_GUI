/**
 * Parses the `check` rules carried by `ytdlpOptions.json` and judges one value against them.
 *
 * Each rule mirrors what yt-dlp itself accepts, not what looks tidy: `--audio-quality` also takes a
 * bitrate, `--sub-langs` also takes a regex, `--remux-video` also takes `aac>m4a` chains. A rule that
 * is stricter than yt-dlp turns a working configuration into a red row.
 *
 * The same JSON is read by `src-tauri/src/config/serialize.rs`, so a rule lives in exactly one place
 * and the Rust side never learns a second opinion about what is legal.
 */
import type { ManagedKey } from './options'
import manifest from '../shared/ytdlpOptions.json'

export type RuleId =
  | 'free'
  | 'enum'
  | 'enumlist'
  | 'enumrules'
  | 'int'
  | 'num'
  | 'quality'
  | 'rate'
  | 'retries'
  | 'sleep'
  | 'proxy'
  | 'path'
  | 'template'
  | 'langs'
  | 'sponsor'
  | 'runtime'
  | 'remote'

/** A rule that failed, plus the bits its message needs. */
export interface Problem {
  rule: RuleId | 'linebreak' | 'quote'
  min?: number
  max?: number
  choices?: string[]
}

export interface Rule {
  id: RuleId
  /** `Number.POSITIVE_INFINITY` when the declaration said `inf`. */
  min?: number
  max?: number
  choices?: string[]
}

export type Platform = 'windows' | 'posix'

/**
 * The SponsorBlock categories `yt_dlp/postprocessor/sponsorblock.py` knows about — the list
 * `--sponsorblock-mark` / `--sponsorblock-remove` take when their `check` names no set of its own.
 */
export const SPONSOR_CATEGORIES = [
  'sponsor',
  'intro',
  'outro',
  'selfpromo',
  'preview',
  'filler',
  'interaction',
  'music_offtopic',
  'poi_highlight',
  'chapter',
  'hook',
]

/** Two shorthands on top of the categories: `all`, and `default`, which is `all,-filler`. */
const SPONSOR_SHORTHAND = ['all', 'default']

const KNOWN: RuleId[] = [
  'free',
  'enum',
  'enumlist',
  'enumrules',
  'int',
  'num',
  'quality',
  'rate',
  'retries',
  'sleep',
  'proxy',
  'path',
  'template',
  'langs',
  'sponsor',
  'runtime',
  'remote',
]

const CHECKS = new Map<string, string>(
  (manifest as { managed: { key: string; check?: string }[] }).managed
    .filter((entry) => entry.check !== undefined)
    .map((entry) => [entry.key, entry.check as string]),
)

export function checkOf(key: ManagedKey): string | undefined {
  return CHECKS.get(key)
}

/** An unknown rule name falls back to `free`: a typo must not lock a row shut. */
export function parseRule(raw: string | undefined): Rule {
  if (!raw) return { id: 'free' }
  const colon = raw.indexOf(':')
  const name = (colon === -1 ? raw : raw.slice(0, colon)) as RuleId
  if (!KNOWN.includes(name)) return { id: 'free' }
  const arg = colon === -1 ? '' : raw.slice(colon + 1)
  switch (name) {
    case 'enum':
    case 'enumlist':
    case 'enumrules':
    case 'sponsor': {
      const choices = arg.split('|').filter((part) => part !== '')
      // A bare `sponsor` means "the category list", not "no value is legal".
      const fallback = name === 'sponsor' && choices.length === 0 ? SPONSOR_CATEGORIES : choices
      return { id: name, choices: fallback }
    }
    case 'int':
    case 'num': {
      const [min, max] = arg.split('..')
      return {
        id: name,
        min: Number(min),
        max: max === 'inf' ? Number.POSITIVE_INFINITY : Number(max),
      }
    }
    default:
      return { id: name }
  }
}

export function currentPlatform(): Platform {
  return typeof navigator !== 'undefined' && /Windows/i.test(navigator.userAgent) ? 'windows' : 'posix'
}

/** Empty means "unset", which is always allowed; the panel turns it into an absent line. */
export function validate(raw: string, rule: Rule, platform: Platform): Problem | null {
  if (raw.trim() === '') return null
  // The conf is one line and values are not escaped, so these two fail on every rule alike.
  if (raw.includes('\n') || raw.includes('\r')) return { rule: 'linebreak' }
  if (raw.includes('"')) return { rule: 'quote' }

  const text = raw.trim()
  switch (rule.id) {
    case 'free':
      return null
    case 'enum':
      return rule.choices?.includes(text) ? null : { rule: 'enum', choices: rule.choices }
    case 'enumlist':
      return everySegment(text, '/', (part) => rule.choices?.includes(part) === true)
        ? null
        : { rule: 'enumlist', choices: rule.choices }
    case 'enumrules':
      // `aac>m4a/mov>mp4/mkv` is legal: a slash chain of plain containers or `source>target` rules.
      return everySegment(text, '/', (part) => {
        const [from, to] = part.split('>')
        const ok = (v: string) => rule.choices?.includes(v) === true
        return to === undefined ? ok(from) : ok(from) && ok(to)
      })
        ? null
        : { rule: 'enumrules', choices: rule.choices }
    case 'int':
      return inRange(text, rule, /^-?\d+$/) ? null : { rule: 'int', min: rule.min, max: rule.max }
    case 'num':
      return inRange(text, rule, /^-?\d+(\.\d+)?$/) ? null : { rule: 'num', min: rule.min }
    case 'quality':
      // "a value between 0 (best) and 10 (worst) for VBR or a specific bitrate like 128K"
      return /^(10|[0-9])$/.test(text) || /^\d+(\.\d+)?[KMGkmg]$/.test(text) ? null : { rule: 'quality' }
    case 'rate':
      return RATE.test(text) ? null : { rule: 'rate' }
    case 'retries':
      return /^(\d+|infinite)$/i.test(text) ? null : { rule: 'retries' }
    case 'sleep':
      return /^((http|fragment|file_access|extractor):)?(\d+(\.\d+)?|(linear|exp)=\d+(\.\d+)?(:(\d+(\.\d+)?)?){0,2})$/.test(
        text,
      )
        ? null
        : { rule: 'sleep' }
    case 'proxy':
      return /^(https?|socks4a?|socks5h?):\/\/\S+$/i.test(text) ? null : { rule: 'proxy' }
    case 'path':
      return pathProblem(stripTypes(text), platform, 'path')
    case 'template':
      // `%(title)s` is syntax, not a path, so only characters that are illegal everywhere are cut.
      return pathProblem(stripTypes(text).replace(/%\([^)]*\)[a-zA-Z]/g, ''), platform, 'template')
    case 'langs':
      // A language code, a regex such as `en.*`, `all`, or a `-` prefixed exclusion.
      return text.split(',').every((part) => LANGUAGE.test(part.trim())) ? null : { rule: 'langs' }
    case 'sponsor': {
      const known = rule.choices?.length ? rule.choices : SPONSOR_CATEGORIES
      return everySegment(text, ',', (part) => {
        const bare = (part.startsWith('-') ? part.slice(1) : part).trim()
        return SPONSOR_SHORTHAND.includes(bare) || known.includes(bare)
      })
        ? null
        : { rule: 'sponsor', choices: known }
    }
    case 'runtime':
      return /^(deno|node|quickjs|bun)(:.+)?$/.test(text) ? null : { rule: 'runtime' }
    case 'remote':
      return /^ejs:(npm|github)$/.test(text) ? null : { rule: 'remote' }
    default:
      return null
  }
}

function everySegment(text: string, sep: string, ok: (part: string) => boolean): boolean {
  const parts = text.split(sep).map((part) => part.trim())
  return parts.length > 0 && parts.every((part) => part !== '' && ok(part))
}

function inRange(text: string, rule: Rule, shape: RegExp): boolean {
  if (!shape.test(text)) return false
  const value = Number(text)
  return value >= (rule.min ?? Number.NEGATIVE_INFINITY) && value <= (rule.max ?? Number.POSITIVE_INFINITY)
}

/**
 * `-P temp:D:\tmp` and `-o thumbnail:%(title)s.png` carry a file-type prefix. Only the types yt-dlp
 * documents are peeled off, so a Windows drive letter is never mistaken for one.
 */
const TYPES =
  /^(home|temp|subtitle|thumbnail|description|infojson|link|chapter|pl_video|pl_thumbnail|pl_description|pl_infojson):/i

function stripTypes(text: string): string {
  return text.replace(TYPES, '')
}

/**
 * `C:\Downloads` is legal on Windows even though it holds a colon, so a drive letter is the one
 * place a colon is exempt. Treating every colon as illegal would reject the default paths.
 */
function pathProblem(text: string, platform: Platform, rule: 'path' | 'template'): Problem | null {
  // The name of the rule matters: the message has to talk about the field the user edited.
  if (/[<>"|?*]/.test(text)) return platform === 'windows' ? { rule } : null
  // A NUL byte truncates the value in the conf on every platform.
  if (text.includes('\0')) return { rule }
  if (platform === 'windows' && text.replace(/^[A-Za-z]:/, '').includes(':')) return { rule }
  return null
}

const RATE = /^\d+(\.\d+)?[KMGkmg]?(-\d+(\.\d+)?[KMGkmg]?)?$/

/** A tag, `all`, or a regex (`en.*`, `zh-Hans`), optionally `-` prefixed to exclude. */
const LANGUAGE = /^-?[\w.*+?|[\]()\\-]+$/
