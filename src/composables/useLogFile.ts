import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { mergeEntries, parseLine } from '../lib/logs'
import type { LogEntry, LogSource } from '../lib/logs'

/** Enough to scroll through one incident without asking the file twice a second. */
const TAIL_LINES = 800

/** The folder names the backend knows; the UI's own name for the second one is shorter. */
const DIRS: Record<LogSource, string> = { gui: 'gui', ytdlp: 'yt-dlp' }

function parsed(lines: string[], source: LogSource): LogEntry[] {
  return lines
    .map((line) => parseLine(line, source))
    .filter((entry): entry is LogEntry => entry !== null)
}

/**
 * The log page's data, read from the two files rather than from an in-memory buffer.
 *
 * Reading files is what makes the page show what the file shows: the buffer used to hold 800 lines
 * that died with the window, while the files keep seven days. Two sources would drift, so there is
 * only one.
 */
export function useLogFile() {
  const entries = ref<LogEntry[]>([])
  /** Days that still have a file, newest first; empty until the first `log_dates` answers. */
  const dates = ref<string[]>([])
  /** `''` means today, which is what the backend assumes when no date is given. */
  const date = ref('')
  const failure = ref(false)

  async function loadDates(): Promise<void> {
    try {
      const [gui, ytdlp] = await Promise.all([
        invoke<string[]>('log_dates', { kind: DIRS.gui }),
        invoke<string[]>('log_dates', { kind: DIRS.ytdlp }),
      ])
      // Both files do not necessarily exist on the same days.
      dates.value = [...new Set([...gui, ...ytdlp])].sort().reverse()
    } catch {
      dates.value = []
    }
  }

  async function refresh(): Promise<void> {
    const query = { date: date.value === '' ? null : date.value, lines: TAIL_LINES }
    try {
      const [gui, ytdlp] = await Promise.all([
        invoke<string[]>('log_tail', { kind: DIRS.gui, ...query }),
        invoke<string[]>('log_tail', { kind: DIRS.ytdlp, ...query }),
      ])
      entries.value = mergeEntries([...parsed(gui, 'gui'), ...parsed(ytdlp, 'ytdlp')])
      failure.value = false
    } catch {
      // A missing folder or an unreadable file is not an error the page can act on; it shows empty.
      entries.value = []
      failure.value = true
    }
  }

  return { entries, dates, date, failure, loadDates, refresh }
}
