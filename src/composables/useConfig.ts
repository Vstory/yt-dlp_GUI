import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { pushLog } from './useLog'

export interface ConfigFile {
  label: 'portable' | 'home' | 'user' | 'system'
  path: string
  entries: string[]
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

  return { exe, files, loading, loaded, refresh }
}
