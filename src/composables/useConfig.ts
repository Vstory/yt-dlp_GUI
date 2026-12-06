import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { pushLog } from './useLog'

export interface ConfigFile {
  label: 'portable' | 'home' | 'user' | 'system'
  path: string
  entries: string[]
  /** Best effort: ASCII / UTF-8 / GBK / UTF-16LE… */
  encoding: string
  /** False for ASCII/UTF-8 files — nothing to convert. */
  convertible: boolean
}

const files = ref<ConfigFile[]>([])
const exe = ref<string | null>(null)
const loading = ref(false)
const loaded = ref(false)

/**
 * yt-dlp loads every file it finds and later ones win, so the list is shown in load order. We never
 * pass --ignore-config: what is listed here is what actually applies.
 */
export function useConfig() {
  async function refresh() {
    loading.value = true
    try {
      const status = await invoke<{ exe: string | null; files: ConfigFile[] }>('ytdlp_config')
      exe.value = status.exe
      files.value = status.files
    } catch (err) {
      files.value = []
      exe.value = null
      pushLog(`config: ${String(err)}`)
    } finally {
      loading.value = false
      loaded.value = true
    }
  }

  /** Rewrites the file as UTF-8 and reloads: the command returns the fresh listing itself. */
  async function convert(path: string) {
    loading.value = true
    try {
      const status = await invoke<{ exe: string | null; files: ConfigFile[] }>(
        'ytdlp_config_to_utf8',
        { path },
      )
      exe.value = status.exe
      files.value = status.files
      pushLog(`config: ${path} → UTF-8（原文件保留为 .gbk.bak）`)
    } catch (err) {
      pushLog(`config: ${String(err)}`)
    } finally {
      loading.value = false
      loaded.value = true
    }
  }

  return { exe, files, loading, loaded, refresh, convert }
}
