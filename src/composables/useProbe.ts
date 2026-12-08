import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MediaInfo, Plan, ProbeResult } from '../types'

const media = ref<MediaInfo | null>(null)
const plan = ref<Plan | null>(null)
const warnings = ref<string[]>([])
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
  /** `format` is the read-mode expression; empty means "let the config decide", as `-J` always did. */
  async function probe(url: string, useCookies: boolean, format = '') {
    if (!url.trim()) return
    loading.value = true
    errorCode.value = null
    errorDetail.value = ''
    try {
      const result = await invoke<ProbeResult>('probe', {
        url: url.trim(),
        useCookies,
        format: format.trim() || null,
      })
      media.value = result.media
      plan.value = result.plan
      warnings.value = result.warnings
    } catch (err) {
      media.value = null
      plan.value = null
      warnings.value = []
      const { code, detail } = splitError(err)
      errorCode.value = code
      errorDetail.value = detail
    } finally {
      loading.value = false
    }
  }

  return { media, plan, warnings, loading, errorCode, errorDetail, probe }
}
