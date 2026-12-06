import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MediaInfo } from '../types'

const media = ref<MediaInfo | null>(null)
const loading = ref(false)
const errorCode = ref<string | null>(null)

/** Backend rejects with `E_XXX|detail`; the code picks the localized sentence, the detail goes to the log. */
function splitError(err: unknown): string {
  const text = typeof err === 'string' ? err : String(err)
  return text.split('|')[0]?.trim() || 'E_PROBE_FAILED'
}

export function useProbe() {
  async function probe(url: string) {
    if (!url.trim()) return
    loading.value = true
    errorCode.value = null
    try {
      media.value = await invoke<MediaInfo>('probe', { url: url.trim() })
    } catch (err) {
      media.value = null
      errorCode.value = splitError(err)
    } finally {
      loading.value = false
    }
  }

  return { media, loading, errorCode, probe }
}
