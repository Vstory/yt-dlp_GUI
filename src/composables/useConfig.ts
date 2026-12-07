import { computed, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { downloadDir } from '@tauri-apps/api/path'
import { pushLog } from './useLog'
import { apply, defaults, fromOptions } from '../lib/derive'
import { derivedKeys } from '../lib/options'
import { invalidOptions } from '../lib/invalid'
import { decodeError } from '../lib/errorCode'
import type { Derived } from '../lib/derive'
import type { DecodedError } from '../lib/errorCode'
import type { InvalidOption } from '../lib/invalid'
import type { ManagedKey, OptionValue, YtdlpOptions } from '../lib/options'

export interface ConfigLayout {
  confPath: string
  dataDir: string
  /** The install folder was not writable, so `dataDir` is somewhere under the user profile. */
  fellBack: boolean
  /** Present only when `fellBack`: what was probed and which step said no. */
  fallbackReason?: ProbeFailure
}

export interface ProbeFailure {
  path: string
  /** `unknown-exe-dir` | `create-dir` | `write-probe` — mapped to a sentence in the locale files. */
  stage: string
  osError?: number
}

interface WriteResult {
  confPath: string
  bytes: number
}

export type WriteState = 'idle' | 'pending' | 'saving' | 'saved' | 'failed'

const STORAGE_KEY = 'ytdlpOptions'
/** The panel's own controls, which have no yt-dlp name to store them under. */
const DERIVED_KEY = 'ytdlpDerived'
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

/**
 * A stored state wins; otherwise the derived controls are rebuilt from whatever the options already
 * say, so a profile that predates them (or a conf adopted from disk) still lands on the right rows.
 */
function loadDerived(options: YtdlpOptions): Derived {
  try {
    const raw = localStorage.getItem(DERIVED_KEY)
    if (raw) {
      const parsed: unknown = JSON.parse(raw)
      if (parsed && typeof parsed === 'object') return { ...defaults, ...(parsed as Partial<Derived>) }
    }
  } catch {
    // fall through to the reverse mapping
  }
  return { ...defaults, ...fromOptions(options) }
}

const options = ref<YtdlpOptions>(load())
const derived = ref<Derived>(loadDerived(options.value))
const layout = ref<ConfigLayout | null>(null)
const state = ref<WriteState>('idle')
const errorCode = ref<string | null>(null)
/** The same failure, kept in pieces: the file layer's refusal names both a row and a rule. */
const error = ref<DecodedError | null>(null)

/** Set by the download gate so the config page can scroll to the row that has to be fixed. */
const focusKey = ref<ManagedKey | null>(null)

/** Every stored option the rules would refuse today; the sidebar badge and the download gate read it. */
const invalid = computed<InvalidOption[]>(() => invalidOptions(options.value))

function focusOn(key: ManagedKey | null) {
  focusKey.value = key
}

function recordError(err: unknown) {
  error.value = decodeError(err)
  errorCode.value = error.value.code
}

/**
 * The derived keys are owned by `derived`, not by `options`: clear them first so switching a
 * control off actually removes the line instead of leaving the last value behind.
 */
function merge() {
  const next = { ...options.value }
  for (const key of derivedKeys) delete next[key]
  Object.assign(next, apply(derived.value))
  options.value = next
}

watch(options, () => localStorage.setItem(STORAGE_KEY, JSON.stringify(options.value)), { deep: true })

watch(
  derived,
  () => {
    localStorage.setItem(DERIVED_KEY, JSON.stringify(derived.value))
    merge()
  },
  { deep: true },
)

let timer: ReturnType<typeof setTimeout> | undefined

async function flush() {
  if (!layout.value) return
  state.value = 'saving'
  errorCode.value = null
  error.value = null
  try {
    await invoke<WriteResult>('config_write', { options: options.value })
    state.value = 'saved'
  } catch (err) {
    state.value = 'failed'
    recordError(err)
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
 * the invisible setting this design removes. The derived controls follow the same rule — they are
 * rebuilt from the imported file, so a config with no `-f` puts the pickers back on "auto".
 */
function applyImport(imported: YtdlpOptions) {
  derived.value = { ...defaults, ...fromOptions(imported) }
  const next = { ...imported }
  for (const key of derivedKeys) delete next[key]
  Object.assign(next, apply(derived.value))
  options.value = next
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
  derived.value = { ...defaults, ...fromOptions(stored) }
  options.value = stored
}

async function refreshPaths() {
  try {
    layout.value = await invoke<ConfigLayout>('config_paths')
  } catch (err) {
    layout.value = null
    recordError(err)
    pushLog(`config: ${String(err)}`)
    return
  }
  // Only when nothing was ever stored. Once the panel has written options of its own they stay the
  // source of truth and the file is never read back.
  const fresh = localStorage.getItem(STORAGE_KEY) === null
  if (fresh) {
    await adoptConf()
    clearTimeout(timer)
  }
  merge()
  await seedOutputDir(fresh)
  // Writes the header even when nothing is set: the file is the one place the user can see where
  // the GUI's settings actually live.
  await flush()
}

/**
 * The download page used to own the save folder and `-P` never had a value to fight over. Carry the
 * old one across once, then leave the row alone: without this an upgrade starts saving to whatever
 * working directory the launcher happened to give the process.
 */
async function seedOutputDir(fresh: boolean) {
  const legacy = localStorage.getItem('outDir')?.trim() ?? ''
  localStorage.removeItem('outDir')
  if (options.value['-P'] !== undefined) return
  if (legacy !== '') {
    options.value = { ...options.value, '-P': legacy }
    return
  }
  // A brand new profile: start where the old default did. Clearing the row later is a decision,
  // not something to override on the next launch.
  if (!fresh) return
  const folder = await downloadDir().catch(() => '')
  if (folder !== '') options.value = { ...options.value, '-P': folder }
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

function setDerived(patch: Partial<Derived>) {
  derived.value = { ...derived.value, ...patch }
}

export function useConfig() {
  return {
    options,
    derived,
    layout,
    state,
    errorCode,
    error,
    invalid,
    focusKey,
    focusOn,
    importError,
    refreshPaths,
    setOption,
    setDerived,
    previewImport,
    applyImport,
    flush,
  }
}
