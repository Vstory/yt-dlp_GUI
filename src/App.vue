<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { downloadDir } from '@tauri-apps/api/path'
import ToolStatusBar from './components/ToolStatusBar.vue'
import UrlBar from './components/UrlBar.vue'
import MediaCard from './components/MediaCard.vue'
import DownloadBar from './components/DownloadBar.vue'
import TaskList from './components/TaskList.vue'
import LogPanel from './components/LogPanel.vue'
import CookiePanel from './components/CookiePanel.vue'
import ConfigCard from './components/ConfigCard.vue'
import ImportDialog from './components/ImportDialog.vue'
import { useTools } from './composables/useTools'
import { useProbe } from './composables/useProbe'
import { useDownload } from './composables/useDownload'
import { hostOf, useCookies } from './composables/useCookies'
import { useConfig } from './composables/useConfig'
import { useTheme } from './composables/useTheme'
import type { ThemeChoice } from './composables/useTheme'

const { t, te, locale } = useI18n()
const { choice: themeChoice, set: setTheme } = useTheme()
const { status, checking, refresh } = useTools()
const { media, loading, errorCode, errorDetail, probe } = useProbe()
const { tasks, logLines, starting, start, cancel } = useDownload()
const { files: cookieFiles, refresh: refreshCookies, matchFor } = useCookies()
const {
  options: ytdlpOptions,
  derived: configDerived,
  layout: configLayout,
  state: configState,
  errorCode: configError,
  refreshPaths: refreshConfig,
  setOption,
  setDerived,
} = useConfig()

const url = ref('')
// Off by default: a cookie file is only worth sending when the site actually asks for it.
const cookiesEnabled = ref(localStorage.getItem('useCookies') === '1')
const cookiePanel = ref(false)
// The switch is a preference, so it survives a restart; the command itself takes effect at once.
const logDebug = ref(localStorage.getItem('logDebug') === '1')
const importOpen = ref(false)
const startError = ref<string | null>(null)
const hint = ref('')
let hintTimer: ReturnType<typeof setTimeout> | undefined

function flashHint(text: string) {
  hint.value = text
  clearTimeout(hintTimer)
  hintTimer = setTimeout(() => (hint.value = ''), 4000)
}

onMounted(() => {
  refresh()
  refreshCookies()
  refreshConfig()
  // The backend starts at Info; replay whatever the user left switched on.
  void applyLogDebug(logDebug.value)
})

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
    flashHint(localized('noLogs'))
  }
}

/** A finished task points at a file that may already be gone; the hint says so instead of a dead click. */
async function openOutFolder(path: string) {
  try {
    await invoke('open_out_folder', { path })
  } catch {
    flashHint(localized('E_OPEN_DIR'))
  }
}

/** The saved-folder row's own value wins; without one, yt-dlp writes to the OS download folder. */
async function openDownloadDir() {
  const configured = ytdlpOptions.value['-P']
  const last = [...tasks.value].reverse().find((task) => task.outPath)
  const target =
    (typeof configured === 'string' && configured.trim()) || last?.outPath || (await downloadDir())
  await openOutFolder(target)
}

watch(cookiesEnabled, (value) => localStorage.setItem('useCookies', value ? '1' : '0'))

const toolMissing = computed(() => !!status.value && !status.value.ytdlp.found)
const matchedCookie = computed(() => matchFor(url.value))

function localized(code: string): string {
  return te(`error.${code}`) ? t(`error.${code}`) : t(`error.unknown`)
}

const errorText = computed(() => (errorCode.value ? localized(errorCode.value) : ''))

/** yt-dlp says one of these when the site wants a signed-in session. */
const needsCookie = computed(() =>
  /sign in to confirm|login required|use --cookies|cookies for the authentication|需要登录|确认你不是机器人/i.test(
    errorDetail.value,
  ),
)

function toggleLocale() {
  const next = locale.value === 'en' ? 'zh-CN' : 'en'
  locale.value = next
  localStorage.setItem('locale', next)
}

async function fetchInfo() {
  await probe(url.value, cookiesEnabled.value)
}

/** Paste fills the box and probes in one go — that is the whole point of the button. */
function onPasted(pasted: string) {
  url.value = pasted
  void fetchInfo()
}

async function startDownload() {
  if (!media.value) return
  startError.value = null
  try {
    await start({
      url: url.value.trim(),
      title: media.value.title,
      useCookies: cookiesEnabled.value,
    })
  } catch (err) {
    startError.value = localized(String(err).split('|')[0])
  }
}
</script>

<template>
  <main class="shell">
    <header>
      <div>
        <h1>{{ t('app.title') }}</h1>
        <p class="sub">{{ t('app.subtitle') }}</p>
      </div>
      <div class="head-actions">
        <select
          class="theme"
          :value="themeChoice"
          :title="t('theme.label')"
          :aria-label="t('theme.label')"
          @change="setTheme(($event.target as HTMLSelectElement).value as ThemeChoice)"
        >
          <option value="system">{{ t('theme.system') }}</option>
          <option value="light">{{ t('theme.light') }}</option>
          <option value="dark">{{ t('theme.dark') }}</option>
        </select>
        <button class="ghost" @click="toggleLocale">{{ locale === 'en' ? '中文' : 'EN' }}</button>
      </div>
    </header>

    <ToolStatusBar :status="status" :checking="checking" @recheck="refresh" />

    <UrlBar
      v-model="url"
      :loading="loading"
      :disabled="toolMissing"
      @probe="fetchInfo"
      @pasted="onPasted"
      @paste-miss="flashHint(t('url.pasteMiss'))"
    />

    <div class="cookieRow">
      <label class="check">
        <input v-model="cookiesEnabled" type="checkbox" />
        <span>{{ t('cookies.use') }}</span>
      </label>
      <span v-if="cookiesEnabled" class="muted">
        {{ matchedCookie ? `${matchedCookie.domain}_cookies.txt` : t('cookies.noMatch') }}
      </span>
      <button class="ghost small" @click="cookiePanel = true">
        {{ t('cookies.manage') }}<em v-if="cookieFiles.length">({{ cookieFiles.length }})</em>
      </button>
    </div>

    <ConfigCard
      :layout="configLayout"
      :options="ytdlpOptions"
      :derived="configDerived"
      :state="configState"
      :error-code="configError"
      @update="setOption"
      @update-derived="setDerived"
      @import="importOpen = true"
    />

    <p v-if="errorText" class="error">{{ errorText }} <span class="muted">{{ t('error.detailHint') }}</span></p>
    <p v-if="needsCookie" class="hint">
      {{ t('cookies.needHint') }}
      <button class="linkish" @click="cookiePanel = true">{{ t('cookies.manage') }}</button>
    </p>
    <p v-if="hint" class="hint">{{ hint }}</p>

    <section v-if="media" class="card">
      <MediaCard :media="media" />
      <DownloadBar :disabled="toolMissing" :busy="starting" @start="startDownload" />
      <p v-if="startError" class="error">{{ startError }}</p>
    </section>
    <section v-else class="card empty">
      <p class="muted">{{ t('media.empty') }}</p>
    </section>

    <TaskList v-if="tasks.length" :tasks="tasks" @cancel="cancel" @open-folder="openOutFolder" />
    <LogPanel
      :lines="logLines"
      :debug="logDebug"
      @toggle-debug="toggleLogDebug"
      @open-logs="openLogs"
      @open-downloads="openDownloadDir"
    />

    <CookiePanel :open="cookiePanel" :domain-hint="hostOf(url)" @close="cookiePanel = false" />
    <ImportDialog :open="importOpen" @close="importOpen = false" />
  </main>
</template>

<style scoped>
.shell { display: flex; flex-direction: column; gap: 14px; padding: 20px; height: 100%; overflow: auto; }
header { display: flex; align-items: flex-start; justify-content: space-between; }
.head-actions { display: flex; gap: 8px; align-items: center; }
/* A select, not a button that cycles: the current value has to be readable, not remembered. */
.theme {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 8px; font: inherit; font-size: 12px; cursor: pointer;
}
.theme:hover { border-color: var(--accent); }
h1 { margin: 0; font-size: 18px; font-weight: 600; }
.sub { margin: 4px 0 0; color: var(--muted); font-size: 13px; }
.card {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 16px; display: flex; flex-direction: column; gap: 16px;
}
.card.empty { align-items: center; justify-content: center; min-height: 160px; }
.muted { color: var(--muted); margin: 0; }
.error { margin: 0; color: var(--bad); font-size: 13px; }
.hint { margin: 0; color: var(--muted); font-size: 12px; display: flex; align-items: center; gap: 8px; }
.cookieRow { display: flex; align-items: center; gap: 10px; font-size: 12px; }
.check { display: inline-flex; align-items: center; gap: 6px; cursor: pointer; }
.check input { cursor: pointer; accent-color: var(--accent); }
.cookieRow .muted { font-size: 12px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
.ghost.small { padding: 2px 8px; }
.ghost em { font-style: normal; color: var(--muted); margin-left: 2px; }
.linkish {
  background: transparent; border: 0; color: var(--accent);
  cursor: pointer; font: inherit; font-size: 12px; padding: 0; text-decoration: underline;
}
</style>
