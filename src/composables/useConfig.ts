import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { pushLog } from './useLog'

export interface ConfigFile {
  label: 'portable' | 'home' | 'user' | 'system'
  path: string
  entries: string[]
}

const files = ref<ConfigFile[]>([])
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
      const status = await invoke<{ files: ConfigFile[] }>('ytdlp_config')
      files.value = status.files
    } catch (err) {
      files.value = []
      pushLog(`config: ${String(err)}`)
    } finally {
      loading.value = false
      loaded.value = true
    }
  }

  return { files, loading, loaded, refresh }
}
