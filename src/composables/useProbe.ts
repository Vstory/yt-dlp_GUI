import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MediaInfo } from '../types'
import { pushLog } from './useLog'

const media = ref<MediaInfo | null>(null)
const loading = ref(false)
const errorCode = ref<string | null>(null)
const errorDetail = ref('')

/**
 * Backend rejects with `E_XXX|detail`. The code picks the localized sentence; the detail (yt-dlp's
 * own stderr) goes to the log, because "读取视频信息失败" alone cannot tell a bad URL from a site
 * that wants cookies. Split on the first `|` only: the detail itself may contain more.
 */
function splitError(err: unknown): { code: string; detail: string } {
  const text = typeof err === 'string' ? err : String(err)
  const at = text.indexOf('|')
  if (at < 0) return { code: text.trim() || 'E_PROBE_FAILED', detail: '' }
  return { code: text.slice(0, at).trim(), detail: text.slice(at + 1).trim() }
}

export function useProbe() {
  async function probe(url: string, useCookies: boolean) {
    if (!url.trim()) return
    loading.value = true
    errorCode.value = null
    errorDetail.value = ''
    try {
      media.value = await invoke<MediaInfo>('probe', { url: url.trim(), useCookies })
    } catch (err) {
      media.value = null
      const { code, detail } = splitError(err)
      errorCode.value = code
      errorDetail.value = detail
      pushLog(`probe: ${detail || code}`)
    } finally {
      loading.value = false
    }
  }

  return { media, loading, errorCode, errorDetail, probe }
}
