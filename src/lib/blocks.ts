/**
 * The pure half of the clickable chips: what a row offers, where an insert lands, and what is wrong
 * with a template yt-dlp would otherwise accept without a word.
 *
 * Two things are worth knowing before editing this file.
 *
 * yt-dlp does not complain about a misspelt field. `-o "%(titel)s.%(ext)s"` writes `NA.mp4` and says
 * nothing; `-o "thumnail:%(title)s.%(ext)s"` treats the prefix as part of the filename. `templateProblems`
 * exists because the panel has to be the thing that notices.
 *
 * The field list is generated (`scripts/extract-template-fields.py`), not typed here, so it can only
 * be wrong in the same place the README is.
 */
import templateFields from '../shared/templateFields.json'
import blockSyntax from '../shared/blockSyntax.json'
import { TYPE_PREFIXES } from './validate'
import type { ManagedKey } from './options'

export type FieldCategory =
  | 'ident'
  | 'title'
  | 'uploader'
  | 'time'
  | 'playlist'
  | 'media'
  | 'music'
  | 'extra'
  | 'table'

export const fieldCategories = templateFields.categories as FieldCategory[]

const FIELDS = templateFields.fields as Record<string, { type: string; category: string }>

export const fieldNames = Object.keys(FIELDS)

export function fieldsOf(category: FieldCategory): string[] {
  return fieldNames.filter((name) => FIELDS[name]?.category === category)
}

export interface Block {
  /** What lands in the box. */
  insert: string
  /** What the chip says, when that is not the whole story (`[height<=1080]` reads better than `height<=1080`). */
  label: string
}

export interface BlockGroup {
  /** Translation suffix: `blocks.<id>`. */
  id: string
  blocks: Block[]
}

interface SyntaxEntry {
  groups?: { id: string; blocks: string[] }[]
  prefixes?: string[]
}

const SYNTAX = blockSyntax as unknown as Record<string, SyntaxEntry>

/**
 * Chips for one row. `formatExpr` is the derived row that writes `-f`, so it borrows that row's
 * syntax instead of inventing a second vocabulary for the same flag.
 */
export function syntaxGroups(key: ManagedKey | 'formatExpr'): BlockGroup[] {
  const entry = SYNTAX[key === 'formatExpr' ? '-f' : key]
  if (!entry?.groups) return []
  return entry.groups.map((group) => ({
    id: group.id,
    blocks: group.blocks.map((value) => ({ insert: value, label: value })),
  }))
}

/** `-o` takes `subtitle:`/`thumbnail:`… in front; `-P` takes the same words. */
export function typePrefixBlocks(key: ManagedKey): Block[] {
  const entry = SYNTAX[key]
  return (entry?.prefixes ?? []).map((value) => ({ insert: value, label: value }))
}

export function snippetFor(field: string): string {
  return `%(${field})s`
}

export interface Insertion {
  text: string
  caret: number
}

/** Replaces the selection (or inserts at the caret when it is empty) and reports where to put it back. */
export function insertAt(text: string, start: number, end: number, snippet: string): Insertion {
  const from = Math.max(0, Math.min(start, text.length))
  const to = Math.max(from, Math.min(end, text.length))
  return {
    text: `${text.slice(0, from)}${snippet}${text.slice(to)}`,
    caret: from + snippet.length,
  }
}

export type TemplateProblemKind = 'unknown-field' | 'unknown-prefix' | 'missing-type'

export interface TemplateProblem {
  kind: TemplateProblemKind
  /** The text that is wrong, as it appears in the box: `titel`, `thumnail`. */
  token: string
  /** For `unknown-field`: the name the user probably meant. */
  suggestion?: string
}

/** Everything between `%(` and `)`, stopping at the first character that ends the field name. */
const TEMPLATE_FIELD = /%\(([^)]*)\)/g
const FIELD_NAME = /^([^.+>&,|]*)/
/** A file-type prefix, but not a Windows drive letter. */
const TYPE_PREFIX = /^([A-Za-z_]+):(?![/\\])/

export function templateProblems(template: string): TemplateProblem[] {
  const problems: TemplateProblem[] = []

  const prefix = TYPE_PREFIX.exec(template.trim())
  if (prefix && !TYPE_PREFIXES.includes(prefix[1].toLowerCase())) {
    problems.push({ kind: 'unknown-prefix', token: prefix[1] })
  }

  for (const match of template.matchAll(TEMPLATE_FIELD)) {
    const body = match[1] ?? ''
    const name = FIELD_NAME.exec(body)?.[1] ?? ''
    // `%()s` and `%(.{id,title})s` address the whole record on purpose.
    if (name === '' || body.startsWith('.')) continue
    if (name in FIELDS) continue
    problems.push({ kind: 'unknown-field', token: name, suggestion: closestField(name) })
  }

  // yt-dlp needs a conversion type after the closing bracket; `%(title)` alone is not a template.
  for (const match of template.matchAll(TEMPLATE_FIELD)) {
    const at = (match.index ?? 0) + match[0].length
    const next = template.charAt(at)
    if (!/[a-zA-Z%]/.test(next)) {
      problems.push({ kind: 'missing-type', token: match[0] })
    }
  }

  return problems
}

/** Two edits is the point where a guess stops being helpful and starts being noise. */
function closestField(name: string): string | undefined {
  let best: string | undefined
  let bestScore = 3
  for (const field of fieldNames) {
    const score = distance(name.toLowerCase(), field.toLowerCase())
    if (score < bestScore) {
      best = field
      bestScore = score
    }
  }
  return best
}

function distance(a: string, b: string): number {
  if (a === b) return 0
  let previous = Array.from({ length: b.length + 1 }, (_, i) => i)
  for (let i = 1; i <= a.length; i += 1) {
    const current = [i]
    for (let j = 1; j <= b.length; j += 1) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1
      current[j] = Math.min(
        (previous[j] ?? 0) + 1,
        (current[j - 1] ?? 0) + 1,
        (previous[j - 1] ?? 0) + cost,
      )
    }
    previous = current
  }
  return previous[b.length] ?? Math.max(a.length, b.length)
}

/**
 * `-r 500K` reaches yt-dlp as 512000 bytes/s: its `parse_bytes` counts 1024 to the K, unlike the
 * decimal reading the suffix invites. Checked against yt-dlp 2026.12.06 rather than assumed.
 */
const UNITS: Record<string, number> = {
  '': 1,
  b: 1,
  k: 1024,
  kib: 1024,
  m: 1024 ** 2,
  mib: 1024 ** 2,
  g: 1024 ** 3,
  gib: 1024 ** 3,
  t: 1024 ** 4,
  tib: 1024 ** 4,
}

export function parseBytes(text: string): number | null {
  const match = /^(\d+(?:\.\d+)?)\s*([a-zA-Z]*)$/.exec(text.trim())
  if (!match) return null
  const unit = UNITS[(match[2] ?? '').toLowerCase()]
  if (unit === undefined) return null
  return Math.round(Number(match[1]) * unit)
}

export function parseRetries(text: string): number | 'infinite' | null {
  const bare = text.trim().toLowerCase()
  if (bare === 'infinite') return 'infinite'
  if (!/^\d+$/.test(bare)) return null
  return Number(bare)
}

export interface ProxyInfo {
  scheme: string
  host: string
  port: string
}

export function parseProxy(text: string): ProxyInfo | null {
  const bare = text.trim()
  if (!bare) return null
  try {
    const url = new URL(bare)
    if (!url.hostname) return null
    return { scheme: url.protocol.replace(':', ''), host: url.hostname, port: url.port }
  } catch {
    return null
  }
}

/**
 * Which rows get checked, and for what. `-o` spells fields; `-P` only carries a file-type prefix.
 * Everything else is plain text and yt-dlp's own parser is the only judge.
 */
export function problemsFor(key: ManagedKey | 'formatExpr', value: string): TemplateProblem[] {
  if (key === '-o') return templateProblems(value)
  if (key === '-P') return templateProblems(value).filter((one) => one.kind === 'unknown-prefix')
  return []
}

/**
 * What a value means once yt-dlp has read it — the one thing the box itself does not show.
 *
 * `500K` looks like 500,000 and is not: yt-dlp counts 1024 to the K. A proxy string hides three
 * facts behind one URL. Retry counts hide nothing, so a plain number returns `None` — only the word
 * `infinite` is worth turning into a sentence.
 */
export type Implication =
  | { kind: 'rate'; min: number; max?: number }
  | { kind: 'retries'; value: 'infinite' }
  | { kind: 'proxy'; scheme: string; host: string; port: string }

/** `-r` takes `500K` and also `500K-1M`; splitting on `-` is safe because no part is negative. */
export function implicationFor(key: ManagedKey | 'formatExpr', value: string): Implication | null {
  const text = value.trim()
  if (!text) return null

  if (key === '-r' || key === '--throttled-rate') {
    const [low = '', high] = text.split('-')
    const min = parseBytes(low)
    if (min === null) return null
    if (high === undefined) return { kind: 'rate', min }
    const max = parseBytes(high)
    return max === null ? null : { kind: 'rate', min, max }
  }

  if (key === '-R' || key === '--fragment-retries' || key === '--file-access-retries') {
    return parseRetries(text) === 'infinite' ? { kind: 'retries', value: 'infinite' } : null
  }

  if (key === '--proxy') {
    const proxy = parseProxy(text)
    return proxy ? { kind: 'proxy', ...proxy } : null
  }

  return null
}
