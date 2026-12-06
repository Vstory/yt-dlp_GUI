import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { pushLog } from './useLog'

export interface CookieFile {
  domain: string
  path: string
  count: number
  bytes: number
}

export interface ImportResult {
  domain: string
  path: string
  count: number
  format: 'netscape' | 'json' | 'header'
}

const files = ref<CookieFile[]>([])
const directory = ref('')
const loading = ref(false)

/** Bare host of a URL, mirroring the backend's extraction (no port, no userinfo, lower case). */
export function hostOf(url: string): string {
  const rest = url.includes('://') ? url.slice(url.indexOf('://') + 3) : url
  const authority = rest.split(/[/?#]/)[0] ?? ''
  const host = (authority.split('@').pop() ?? '').split(':')[0] ?? ''
  return host.trim().replace(/^\.+/, '').toLowerCase()
}

export function useCookies() {
  async function refresh() {
    loading.value = true
    try {
      directory.value = await invoke<string>('cookies_dir')
      files.value = await invoke<CookieFile[]>('cookies_list')
    } catch (err) {
      directory.value = ''
      files.value = []
      pushLog(`cookies: ${String(err)}`)
    } finally {
      loading.value = false
    }
  }

  async function save(domain: string, raw: string) {
    const result = await invoke<ImportResult>('cookies_import', { domain, raw })
    await refresh()
    return result
  }

  async function read(domain: string) {
    return invoke<string>('cookies_read', { domain })
  }

  async function remove(domain: string) {
    await invoke('cookies_delete', { domain })
    await refresh()
  }

  async function openDir() {
    await invoke('open_cookies_dir')
  }

  /** Same parent-domain fallback as the backend, so the UI shows what will actually be sent. */
  function matchFor(url: string): CookieFile | null {
    let host = hostOf(url)
    if (!host) return null
    for (;;) {
      const hit = files.value.find((f) => f.domain === host)
      if (hit) return hit
      const dot = host.indexOf('.')
      if (dot < 0) return null
      const parent = host.slice(dot + 1)
      if (!parent.includes('.')) return null
      host = parent
    }
  }

  return { files, directory, loading, refresh, save, read, remove, openDir, matchFor }
}
