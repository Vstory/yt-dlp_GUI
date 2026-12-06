<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { invoke } from '@tauri-apps/api/core'
import TaskList from '../components/TaskList.vue'
import { useDownload } from '../composables/useDownload'
import { filterByTab, running, startable, type TaskTab } from '../lib/tasks'
import { formatBytes } from '../lib/format'

const props = defineProps<{ tab: TaskTab }>()

const { t } = useI18n()
const { tasks, cancel, retry, clearDone, remove } = useDownload()

const visible = computed(() => filterByTab(tasks.value, props.tab))
const canStart = computed(() => startable(tasks.value).length > 0)
const canCancel = computed(() => running(tasks.value).length > 0)
const canClear = computed(() => tasks.value.some((task) => task.status === 'done'))
const activeCount = computed(() => running(tasks.value).length)
const speed = computed(() =>
  running(tasks.value).reduce((sum, task) => sum + (task.speedBps ?? 0), 0),
)

/** Sequential on purpose: `starting` is a single flag, so firing ten retries at once would make the
 *  button flicker between states with no way to tell which task it refers to. */
async function startAll() {
  for (const task of startable(tasks.value)) {
    try {
      await retry(task)
    } catch {
      // One bad row must not stop the queue; it stays in the failed bucket and says why.
    }
  }
}

function cancelAll() {
  for (const task of running(tasks.value)) void cancel(task.id)
}

async function openOutFolder(path: string) {
  try {
    await invoke('open_out_folder', { path })
  } catch {
    // The file may be gone; the row's button is a convenience, not a contract.
  }
}
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t(`nav.${props.tab}`) }}</h1>
      <span class="total">{{ t('tasks.total', { n: tasks.length }) }}</span>
      <div class="actions">
        <button class="ghost" :disabled="!canStart" @click="startAll">{{ t('tasks.startAll') }}</button>
        <button class="ghost" :disabled="!canCancel" @click="cancelAll">{{ t('tasks.cancelAll') }}</button>
        <button class="ghost" :disabled="!canClear" @click="clearDone">{{ t('tasks.clearDone') }}</button>
      </div>
    </header>

    <TaskList
      v-if="visible.length"
      :tasks="visible"
      @cancel="cancel"
      @retry="retry"
      @remove="remove"
      @open-folder="openOutFolder"
    />
    <p v-else class="empty">{{ t(`tasks.empty.${props.tab}`) }}</p>

    <footer class="foot">
      <span>{{ t('tasks.summary', { n: activeCount, speed: formatBytes(speed) }) }}</span>
    </footer>
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 12px; padding: 18px 20px; min-height: 100%; height: 100%; overflow: auto; }
.head { display: flex; align-items: center; gap: 10px; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
.total { color: var(--muted); font-size: 12px; }
.actions { margin-left: auto; display: flex; gap: 8px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 7px; padding: 5px 10px; cursor: pointer; font: inherit; font-size: 12px;
}
.ghost:hover:not(:disabled) { border-color: var(--accent); }
.ghost:disabled { opacity: .45; cursor: default; }
.empty { margin: 40px 0 0; text-align: center; color: var(--muted); font-size: 13px; }
.foot { margin-top: auto; padding-top: 12px; border-top: 1px solid var(--line); color: var(--muted); font-size: 12px; }
</style>
