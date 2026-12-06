<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { downloadDir } from '@tauri-apps/api/path'
import LogPanel from '../components/LogPanel.vue'
import { useDownload } from '../composables/useDownload'
import { useConfig } from '../composables/useConfig'

const { t } = useI18n()
const { tasks, logLines } = useDownload()
const { options: ytdlpOptions } = useConfig()

// The switch is a preference, so it survives a restart; the command itself takes effect at once.
const logDebug = ref(localStorage.getItem('logDebug') === '1')

async function applyLogDebug(enabled: boolean) {
  try {
    await invoke('set_log_debug', { enabled })
  } catch {
    // Logging is a convenience; a failure to switch it must not surface as a download problem.
  }
}

function toggleLogDebug() {
  logDebug.value = !logDebug.value
  localStorage.setItem('logDebug', logDebug.value ? '1' : '0')
  void applyLogDebug(logDebug.value)
}

async function openLogs() {
  try {
    await invoke('open_logs_dir')
  } catch {
    // Nothing useful to say: the button either opens a folder or it does not.
  }
}

/** The saved-folder row's own value wins; without one, yt-dlp writes to the OS download folder. */
async function openDownloadDir() {
  const configured = ytdlpOptions.value['-P']
  const last = [...tasks.value].reverse().find((task) => task.outPath)
  const target =
    (typeof configured === 'string' && configured.trim()) || last?.outPath || (await downloadDir())
  try {
    await invoke('open_out_folder', { path: target })
  } catch {
    // Same as above: a dead target is not worth an error banner on a log page.
  }
}

// The backend starts at Info; replay whatever the user left switched on.
void applyLogDebug(logDebug.value)
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.logs') }}</h1>
    </header>

    <LogPanel
      :lines="logLines"
      :debug="logDebug"
      @toggle-debug="toggleLogDebug"
      @open-logs="openLogs"
      @open-downloads="openDownloadDir"
    />
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 14px; padding: 18px 20px; height: 100%; }
.head { display: flex; align-items: center; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
</style>
