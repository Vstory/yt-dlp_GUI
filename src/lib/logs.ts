/**
 * The two log files share one line shape — `stamp level column text` — so one parser reads both.
 * What the third column means differs: `gui-*.log` puts the logging target there (`start`, `task`,
 * `conf`), `yt-dlp-*.log` puts the task id. The page shows the file's own words either way, and the
 * source column is what tells the two apart.
 *
 * Everything here is a pure function of the lines: the view owns polling, this owns meaning.
 */

export type LogSource = 'gui' | 'ytdlp'
export type LogLevel = 'error' | 'warn' | 'info' | 'debug'
export type SourceFilter = 'all' | LogSource

export interface LogEntry {
  /** `YYYY-MM-DD HH:MM:SS.mmm`, exactly as the file wrote it. Sorts as text. */
  at: string
  /** `null` for a marker this build does not know: the line is still worth showing. */
  level: LogLevel | null
  source: LogSource
  /** Logging target, or task id. */
  kind: string
  text: string
}

/**
 * `2026-12-07 10:11:12.345 INFO  conf    logs=…`. The third column is padded to a fixed width, so
 * the run of spaces before the text is alignment rather than content.
 */
const LINE = /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{3})\s+([A-Z]+)\s+(\S+)\s*(.*)$/

const LEVELS: Record<string, LogLevel> = {
  ERROR: 'error',
  WARN: 'warn',
  INFO: 'info',
  // Trace is written but never offered as a step of its own: it says the same as debug here.
  DEBUG: 'debug',
  TRACE: 'debug',
}

/** `null` when the line is not one of ours; the caller drops it rather than guessing. */
export function parseLine(line: string, source: LogSource): LogEntry | null {
  const match = LINE.exec(line)
  if (!match) return null
  return {
    at: match[1],
    level: LEVELS[match[2]] ?? null,
    source,
    kind: match[3],
    text: match[4] ?? '',
  }
}

/**
 * Both files in one timeline, oldest first. Same millisecond: the GUI line comes first, because it
 * is the one that started the download the yt-dlp line is talking about.
 */
export function mergeEntries(entries: LogEntry[]): LogEntry[] {
  return [...entries].sort((a, b) => {
    if (a.at !== b.at) return a.at < b.at ? -1 : 1
    if (a.source !== b.source) return a.source === 'gui' ? -1 : 1
    return 0
  })
}

export interface Filter {
  source: SourceFilter
  /** Empty means "no level filter", not "no line": the chips start unpressed. */
  levels: Set<LogLevel>
  /** Literal text, case-sensitive — the same contract as `grep -F`. */
  text: string
}

export function filterEntries(entries: LogEntry[], filter: Filter): LogEntry[] {
  return entries.filter((entry) => {
    if (filter.source !== 'all' && entry.source !== filter.source) return false
    if (filter.levels.size > 0 && (entry.level === null || !filter.levels.has(entry.level))) return false
    if (filter.text !== '' && !entry.text.includes(filter.text) && !entry.kind.includes(filter.text)) return false
    return true
  })
}

/** The segmented control's counts: what each source would show, before the level and text filters. */
export function countBySource(entries: LogEntry[]): Record<SourceFilter, number> {
  let gui = 0
  for (const entry of entries) if (entry.source === 'gui') gui += 1
  return { all: entries.length, gui, ytdlp: entries.length - gui }
}

/** `2026-12-07 10:11:12.345` -> `10:11:12`, which is all the column has room for. */
export function clockOf(at: string): string {
  return at.slice(11, 19)
}
