<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { downloadDir } from '@tauri-apps/api/path'
import ToolStatusBar from './components/ToolStatusBar.vue'
import UrlBar from './components/UrlBar.vue'
import MediaCard from './components/MediaCard.vue'
import FormatPicker from './components/FormatPicker.vue'
import DownloadBar from './components/DownloadBar.vue'
import TaskList from './components/TaskList.vue'
import LogPanel from './components/LogPanel.vue'
import { useTools } from './composables/useTools'
import { useProbe } from './composables/useProbe'
import { useDownload } from './composables/useDownload'
import { resolveChoice } from './lib/formats'

const { t, te, locale } = useI18n()
const { status, checking, refresh } = useTools()
const { media, loading, errorCode, probe } = useProbe()
const { tasks, logLines, starting, start, cancel } = useDownload()

const url = ref('')
const selected = ref('best')
const outDir = ref(localStorage.getItem('outDir') ?? '')
const startError = ref<string | null>(null)
const hint = ref('')
let hintTimer: ReturnType<typeof setTimeout> | undefined

function flashHint(text: string) {
  hint.value = text
  clearTimeout(hintTimer)
  hintTimer = setTimeout(() => (hint.value = ''), 4000)
}

onMounted(async () => {
  refresh()
  if (!outDir.value) {
    outDir.value = await downloadDir().catch(() => '')
  }
})

watch(outDir, (value) => localStorage.setItem('outDir', value))

const toolMissing = computed(() => !!status.value && !status.value.ytdlp.found)

function localized(code: string): string {
  return te(`error.${code}`) ? t(`error.${code}`) : t('error.unknown')
}

const errorText = computed(() => (errorCode.value ? localized(errorCode.value) : ''))

function toggleLocale() {
  const next = locale.value === 'en' ? 'zh-CN' : 'en'
  locale.value = next
  localStorage.setItem('locale', next)
}

async function fetchInfo() {
  await probe(url.value)
  if (media.value) selected.value = 'best'
}

/** Paste fills the box and probes in one go — that is the whole point of the button. */
function onPasted(pasted: string) {
  url.value = pasted
  void fetchInfo()
}

async function startDownload() {
  if (!media.value) return
  startError.value = null
  const { formatArg, audioOnly } = resolveChoice(selected.value, media.value.formats)
  try {
    await start({
      url: url.value.trim(),
      format: formatArg,
      audioOnly,
      outDir: outDir.value.trim(),
      title: media.value.title,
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
      <button class="ghost" @click="toggleLocale">{{ locale === 'en' ? '中文' : 'EN' }}</button>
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

    <p v-if="errorText" class="error">{{ errorText }} <span class="muted">{{ t('error.detailHint') }}</span></p>
    <p v-if="hint" class="hint">{{ hint }}</p>

    <section v-if="media" class="card">
      <MediaCard :media="media" />
      <FormatPicker v-model="selected" :formats="media.formats" />
      <DownloadBar v-model:out-dir="outDir" :disabled="toolMissing" :busy="starting" @start="startDownload" />
      <p v-if="startError" class="error">{{ startError }}</p>
    </section>
    <section v-else class="card empty">
      <p class="muted">{{ t('media.empty') }}</p>
    </section>

    <TaskList v-if="tasks.length" :tasks="tasks" @cancel="cancel" />
    <LogPanel :lines="logLines" />
  </main>
</template>

<style scoped>
.shell { display: flex; flex-direction: column; gap: 14px; padding: 20px; height: 100%; overflow: auto; }
header { display: flex; align-items: flex-start; justify-content: space-between; }
h1 { margin: 0; font-size: 18px; font-weight: 600; }
.sub { margin: 4px 0 0; color: var(--muted); font-size: 13px; }
.card {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 16px; display: flex; flex-direction: column; gap: 16px;
}
.card.empty { align-items: center; justify-content: center; min-height: 160px; }
.muted { color: var(--muted); margin: 0; }
.error { margin: 0; color: var(--bad); font-size: 13px; }
.hint { margin: 0; color: var(--muted); font-size: 12px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
</style>
