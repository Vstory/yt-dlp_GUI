import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { ToolsStatus } from '../types'

const status = ref<ToolsStatus | null>(null)
const checking = ref(false)

export function useTools() {
  async function refresh() {
    checking.value = true
    try {
      status.value = await invoke<ToolsStatus>('tools_status')
    } catch {
      // Outside the Tauri shell (plain vite dev) there is no invoke; leave everything unchecked.
      status.value = null
    } finally {
      checking.value = false
    }
  }

  return { status, checking, refresh }
}
