/**
 * The two level dropdowns. Both are preferences rather than options, so they live in localStorage:
 * the conf is the user's parameter file, and a UI habit written into it would be a line yt-dlp has
 * to read back.
 *
 * The GUI level decides what gets **written** to `gui-*.log` — at `error`, info lines never reach
 * the file, and turning the level back up cannot bring back that window. The yt-dlp level decides
 * what the next download passes on its command line.
 */

export type LogLevelName = 'error' | 'warn' | 'info' | 'debug'

export const LEVEL_NAMES: LogLevelName[] = ['error', 'warn', 'info', 'debug']

const GUI_KEY = 'logLevel'
/** alpha.16 wrote `logDebug=1`; that switch only had two positions. */
const GUI_LEGACY_KEY = 'logDebug'
const YTDLP_KEY = 'ytdlpLogLevel'

type Readable = Pick<Storage, 'getItem'>
type Writable = Pick<Storage, 'getItem' | 'setItem'>

function known(value: string | null, fallback: LogLevelName): LogLevelName {
  return value !== null && (LEVEL_NAMES as string[]).includes(value) ? (value as LogLevelName) : fallback
}

export function readGuiLevel(storage: Readable = localStorage): LogLevelName {
  const stored = storage.getItem(GUI_KEY)
  if (stored !== null) return known(stored, 'info')
  return storage.getItem(GUI_LEGACY_KEY) === '1' ? 'debug' : 'info'
}

export function writeGuiLevel(level: LogLevelName, storage: Writable = localStorage): void {
  storage.setItem(GUI_KEY, level)
  // The old key is read once, then gone: leaving it behind would resurrect `debug` on a downgrade.
  storage.setItem(GUI_LEGACY_KEY, '')
}

export function readYtdlpLevel(storage: Readable = localStorage): LogLevelName {
  return known(storage.getItem(YTDLP_KEY), 'info')
}

export function writeYtdlpLevel(level: LogLevelName, storage: Writable = localStorage): void {
  storage.setItem(YTDLP_KEY, level)
}
