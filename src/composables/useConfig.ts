import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { pushLog } from './useLog'
import type { ManagedKey, OptionValue, YtdlpOptions } from '../lib/options'

export interface ConfigLayout {
  confPath: string
  dataDir: string
  /** The install folder was not writable, so `dataDir` is somewhere under the user profile. */
  fellBack: boolean
}

interface WriteResult {
  confPath: string
  bytes: number
}

export type WriteState = 'idle' | 'pending' | 'saving' | 'saved' | 'failed'

const STORAGE_KEY = 'ytdlpOptions'
/** Long enough to swallow a burst of keystrokes, short enough that the file keeps up with the UI. */
const DEBOUNCE_MS = 350

/**
 * `localStorage` is the source of truth: the conf file is a rewrite of it on every change and is
 * never read back. That is what keeps a hand-edited line from surviving as an invisible setting.
 */
function load(): YtdlpOptions {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return {}
    const parsed: unknown = JSON.parse(raw)
    return parsed && typeof parsed === 'object' ? (parsed as YtdlpOptions) : {}
  } catch {
    return {}
  }
}

const options = ref<YtdlpOptions>(load())
const layout = ref<ConfigLayout | null>(null)
const state = ref<WriteState>('idle')
const errorCode = ref<string | null>(null)

watch(options, () => localStorage.setItem(STORAGE_KEY, JSON.stringify(options.value)), { deep: true })

let timer: ReturnType<typeof setTimeout> | undefined

async function flush() {
  if (!layout.value) return
  state.value = 'saving'
  errorCode.value = null
  try {
    await invoke<WriteResult>('config_write', { options: options.value })
    state.value = 'saved'
  } catch (err) {
    state.value = 'failed'
    errorCode.value = String(err).split('|')[0]
    pushLog(`config: ${String(err)}`)
  }
}

function schedule() {
  // Before `config_paths` answers there is nowhere to write, and the initial flush covers it.
  if (!layout.value) return
  state.value = 'pending'
  clearTimeout(timer)
  timer = setTimeout(() => void flush(), DEBOUNCE_MS)
}

watch(options, schedule, { deep: true })

async function refreshPaths() {
  try {
    layout.value = await invoke<ConfigLayout>('config_paths')
  } catch (err) {
    layout.value = null
    errorCode.value = String(err).split('|')[0]
    pushLog(`config: ${String(err)}`)
    return
  }
  // Writes the header even when nothing is set: the file is the one place the user can see where
  // the GUI's settings actually live.
  await flush()
}

/** `null` clears the row, which is the only way to express "use yt-dlp's default" for a text field. */
function setOption(key: ManagedKey, value: OptionValue | null) {
  const next = { ...options.value }
  if (value === null || value === '') {
    delete next[key]
  } else {
    next[key] = value
  }
  options.value = next
}

export function useConfig() {
  return { options, layout, state, errorCode, refreshPaths, setOption, flush }
}
