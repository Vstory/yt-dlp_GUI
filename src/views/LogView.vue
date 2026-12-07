<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import LogToolbar from '../components/log/LogToolbar.vue'
import LogList from '../components/log/LogList.vue'
import { useLogFile } from '../composables/useLogFile'
import { countBySource, filterEntries } from '../lib/logs'
import { readGuiLevel, readYtdlpLevel, writeGuiLevel, writeYtdlpLevel } from '../lib/logLevels'
import type { LogLevel, SourceFilter } from '../lib/logs'
import type { LogLevelName } from '../lib/logLevels'

const props = defineProps<{ active: boolean }>()

const { t } = useI18n()
const { entries, dates, date, loadDates, refresh } = useLogFile()

const source = ref<SourceFilter>('all')
const levels = ref<LogLevel[]>([])
const text = ref('')
const autoScroll = ref(true)
const guiLevel = ref<LogLevelName>(readGuiLevel())
const ytdlpLevel = ref<LogLevelName>(readYtdlpLevel())

const counts = computed(() => countBySource(entries.value))
const shown = computed(() => filterEntries(entries.value, { source: source.value, levels: new Set(levels.value), text: text.value }))

const empty = computed(() => (entries.value.length ? t('log.emptyFiltered') : t('log.empty')))

/** The level decides what gets written, so it goes to the logger rather than into the query. */
async function applyGuiLevel(level: LogLevelName): Promise<void> {
  guiLevel.value = level
  writeGuiLevel(level)
  try {
    await invoke('set_log_level', { level })
  } catch {
    // Logging is a convenience; failing to switch it must not surface as a download problem.
  }
}

function onYtdlpLevel(level: LogLevelName): void {
  ytdlpLevel.value = level
  writeYtdlpLevel(level)
}

/**
 * One second, while this page is the one on screen. `v-show` keeps the component alive across a
 * page switch, so the timer has to follow the prop: polling a hidden page would read two files a
 * second for a window nobody is looking at.
 */
let timer: number | undefined

function start(): void {
  if (timer !== undefined) return
  void loadDates()
  void refresh()
  timer = window.setInterval(() => void refresh(), 1000)
}

function stop(): void {
  if (timer === undefined) return
  window.clearInterval(timer)
  timer = undefined
}

watch(
  () => props.active,
  (active) => {
    if (active) start()
    else stop()
  },
  { immediate: true },
)

watch(date, () => void refresh())

onBeforeUnmount(stop)

// The backend starts at info; replay whatever the user left chosen.
void applyGuiLevel(guiLevel.value)

const copied = ref<'idle' | 'done' | 'failed'>('idle')

/** The filtered lines, not the file: what is on screen is what the user meant to keep. */
async function copy(): Promise<void> {
  try {
    await writeText(shown.value.map((entry) => `${entry.at} ${entry.source} ${entry.text}`).join('\n'))
    copied.value = 'done'
  } catch {
    // A missing `clipboard-manager:allow-write-text` used to fail silently, which made the button
    // look dead. Say so instead.
    copied.value = 'failed'
  }
  setTimeout(() => { copied.value = 'idle' }, 1500)
}

async function openLogs(): Promise<void> {
  try {
    await invoke('open_logs_dir')
  } catch {
    // The button either opens a folder or it does not; nothing useful to say.
  }
}
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.logs') }}</h1>
      <button class="ghost" @click="openLogs">{{ t('log.folder') }}</button>
      <button class="ghost" :class="copied" @click="copy">
        {{ copied === 'failed' ? t('log.copyFail') : copied === 'done' ? t('log.copied') : t('log.copy') }}
      </button>
    </header>

    <LogToolbar
      :counts="counts"
      :source="source"
      :levels="levels"
      :text="text"
      :dates="dates"
      :date="date"
      :gui-level="guiLevel"
      :ytdlp-level="ytdlpLevel"
      :auto-scroll="autoScroll"
      @source="source = $event"
      @levels="levels = $event"
      @text="text = $event"
      @date="date = $event"
      @gui-level="applyGuiLevel"
      @ytdlp-level="onYtdlpLevel"
      @auto-scroll="autoScroll = $event"
    />

    <LogList :entries="shown" :auto-scroll="autoScroll" :empty="empty" />
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 10px; padding: 18px 20px; height: 100%; min-height: 0; }
.head { display: flex; align-items: center; gap: 8px; }
h1 { margin: 0; font-size: 16px; font-weight: 600; margin-right: auto; }
.ghost {
  background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font: inherit; font-size: 11px; cursor: pointer;
}
.ghost:hover { color: var(--text); border-color: var(--accent); }
.ghost.failed { color: var(--bad); border-color: var(--bad); }
</style>
