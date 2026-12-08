import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { readYtdlpLevel } from '../lib/logLevels'

export type TaskStatus = 'downloading' | 'done' | 'failed' | 'cancelled' | 'interrupted'

export interface Task {
  id: string
  title: string
  status: TaskStatus
  percent: number | null
  speedBps: number | null
  etaSec: number | null
  downloadedBytes: number | null
  totalBytes: number | null
  outPath: string | null
  cancelled: boolean
  /** Kept so a failed task can be retried without re-typing the link; absent on records written
   *  by versions that did not store it. */
  url?: string
  useCookies?: boolean
  /** Per-URL switches, kept so a retry repeats what the user actually asked for. */
  format?: string
  extraArgs?: string[]
  ignoreArchive?: boolean
  /** Non-zero yt-dlp exit code, kept so a failed row can say more than "failed". */
  exitCode?: number
}

interface ProgressPayload {
  taskId: string
  percent: number | null
  speedBps: number | null
  etaSec: number | null
  downloadedBytes: number | null
  totalBytes: number | null
  filename: string | null
}

interface DonePayload {
  taskId: string
  code: number
  outPath: string | null
}

/** History survives a restart — the row's "open folder" button is worth nothing if the row itself
 *  is gone the moment the window closes. `downloading` cannot survive (that child process died with
 *  the previous session), so it comes back as `interrupted` instead of pretending to still run. */
const STORAGE_KEY = 'ytdlpTasks'
const HISTORY_LIMIT = 50

function restore(): Task[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return []
    const parsed: unknown = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    return (parsed as Task[]).slice(-HISTORY_LIMIT).map((task) =>
      task.status === 'downloading'
        ? { ...task, status: 'interrupted' as TaskStatus, speedBps: null, etaSec: null }
        : task,
    )
  } catch {
    return []
  }
}

const tasks = ref<Task[]>(restore())

/** Progress arrives several times a second; the debounce keeps localStorage off that path. */
let persistTimer: number | undefined
watch(
  tasks,
  () => {
    window.clearTimeout(persistTimer)
    persistTimer = window.setTimeout(() => {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(tasks.value.slice(-HISTORY_LIMIT)))
    }, 500)
  },
  { deep: true },
)

let listening = false

function find(id: string) {
  return tasks.value.find((t) => t.id === id)
}

/** Listeners are global and installed once; each task is matched by `taskId`. */
async function subscribe() {
  if (listening) return
  listening = true

  await listen<ProgressPayload>('dl://progress', ({ payload }) => {
    const task = find(payload.taskId)
    if (!task) return
    if (payload.percent !== null) task.percent = payload.percent
    task.speedBps = payload.speedBps
    task.etaSec = payload.etaSec
    task.downloadedBytes = payload.downloadedBytes
    task.totalBytes = payload.totalBytes
  })

  await listen<DonePayload>('dl://done', ({ payload }) => {
    const task = find(payload.taskId)
    if (!task) return
    task.outPath = payload.outPath
    task.exitCode = payload.code
    if (task.cancelled) {
      task.status = 'cancelled'
    } else if (payload.code === 0) {
      task.status = 'done'
      task.percent = 100
    } else {
      task.status = 'failed'
    }
    task.speedBps = null
    task.etaSec = null
  })
}

export function useDownload() {
  const starting = ref(false)

  async function start(opts: {
    url: string
    title: string
    useCookies: boolean
    format?: string
    extraArgs?: string[]
    ignoreArchive?: boolean
  }) {
    await subscribe()
    const id = crypto.randomUUID()
    tasks.value.push({
      id,
      title: opts.title,
      status: 'downloading',
      percent: 0,
      speedBps: null,
      etaSec: null,
      downloadedBytes: null,
      totalBytes: null,
      outPath: null,
      cancelled: false,
      url: opts.url,
      useCookies: opts.useCookies,
      format: opts.format || undefined,
      extraArgs: opts.extraArgs?.length ? opts.extraArgs : undefined,
      ignoreArchive: opts.ignoreArchive || undefined,
    })

    starting.value = true
    try {
      await invoke('start_download', {
        taskId: id,
        url: opts.url,
        useCookies: opts.useCookies,
        logLevel: readYtdlpLevel(),
        format: opts.format || null,
        extraArgs: opts.extraArgs ?? null,
        ignoreArchive: opts.ignoreArchive ?? false,
      })
    } catch (err) {
      const task = find(id)
      if (task) task.status = 'failed'
      throw err
    } finally {
      starting.value = false
    }
  }

  async function cancel(id: string) {
    const task = find(id)
    if (task) task.cancelled = true
    // The kill makes the child exit, so `dl://done` settles the final status.
    await invoke('cancel', { taskId: id }).catch(() => {})
  }

  function clearFinished() {
    tasks.value = tasks.value.filter((t) => t.status === 'downloading')
  }

  /** Retry reuses the row instead of appending a second one: the failure record is what the user
   *  is trying to replace, not to keep next to its replacement. */
  async function retry(task: Task) {
    if (!task.url) throw new Error('E_TASK_NO_URL')
    task.status = 'downloading'
    task.percent = 0
    task.speedBps = null
    task.etaSec = null
    task.downloadedBytes = null
    task.totalBytes = null
    task.outPath = null
    task.cancelled = false
    task.exitCode = undefined
    await invoke('start_download', {
      taskId: task.id,
      url: task.url,
      useCookies: task.useCookies ?? false,
      logLevel: readYtdlpLevel(),
      format: task.format || null,
      extraArgs: task.extraArgs ?? null,
      ignoreArchive: task.ignoreArchive ?? false,
    })
  }

  function clearDone() {
    tasks.value = tasks.value.filter((t) => t.status !== 'done')
  }

  function remove(id: string) {
    tasks.value = tasks.value.filter((t) => t.id !== id)
  }

  return { tasks, starting, start, cancel, retry, clearFinished, clearDone, remove }
}
