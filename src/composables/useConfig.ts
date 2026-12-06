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

// Sync so that `applyImport` can set the map, let the debounce arm, and cancel it in the same tick.
watch(options, schedule, { deep: true, flush: 'sync' })

export interface ImportSource {
  label: string
  path: string
  encoding: string
  taken: number
}

export interface IgnoredEntry {
  file: string
  line: number
  text: string
  note: string | null
}

export interface ImportPreview {
  options: YtdlpOptions
  ignored: IgnoredEntry[]
  sources: ImportSource[]
}

const importError = ref<string | null>(null)

async function previewImport(): Promise<ImportPreview | null> {
  importError.value = null
  try {
    return await invoke<ImportPreview>('config_import')
  } catch (err) {
    importError.value = String(err).split('|')[0]
    pushLog(`import: ${String(err)}`)
    return null
  }
}

/**
 * A snapshot, not a merge: whatever the imported config does not mention goes back to "not set".
 * Merging would leave GUI values behind that the imported file never asked for, which is exactly
 * the invisible setting this design removes.
 */
function applyImport(imported: YtdlpOptions) {
  options.value = { ...imported }
  clearTimeout(timer)
  void flush()
}

/**
 * Reads the conf back when this profile has never stored options. A reinstall leaves `Data/` in
 * place — the uninstaller only removes an empty install folder — while the WebView profile that
 * held the panel's copy may be gone, so the file is the only thing left to start from.
 */
async function adoptConf() {
  let stored: YtdlpOptions = {}
  try {
    stored = await invoke<YtdlpOptions>('config_load')
  } catch (err) {
    pushLog(`config: ${String(err)}`)
    return
  }
  options.value = stored && typeof stored === 'object' ? stored : {}
}

async function refreshPaths() {
  try {
    layout.value = await invoke<ConfigLayout>('config_paths')
  } catch (err) {
    layout.value = null
    errorCode.value = String(err).split('|')[0]
    pushLog(`config: ${String(err)}`)
    return
  }
  // Only when nothing was ever stored. Once the panel has written options of its own they stay the
  // source of truth and the file is never read back.
  if (localStorage.getItem(STORAGE_KEY) === null) {
    await adoptConf()
    clearTimeout(timer)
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
  return {
    options,
    layout,
    state,
    errorCode,
    importError,
    refreshPaths,
    setOption,
    previewImport,
    applyImport,
    flush,
  }
}
