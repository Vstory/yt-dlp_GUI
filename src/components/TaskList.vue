<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { Task } from '../composables/useDownload'
import { formatBytes, formatDuration } from '../lib/format'

defineProps<{ tasks: Task[] }>()
const emit = defineEmits<{ cancel: [string]; 'open-folder': [string] }>()

const { t } = useI18n()
</script>

<template>
  <section class="list">
    <p class="caption">{{ t('task.title') }}</p>
    <article v-for="task in tasks" :key="task.id" class="row">
      <div class="head">
        <span class="name" :title="task.title">{{ task.title }}</span>
        <span class="stat" :class="task.status">{{ t(`status.${task.status}`) }}</span>
        <button v-if="task.status === 'downloading'" class="ghost" @click="emit('cancel', task.id)">
          {{ t('download.cancel') }}
        </button>
        <button
          v-else-if="task.status === 'done' && task.outPath"
          class="ghost"
          @click="emit('open-folder', task.outPath!)"
        >
          {{ t('task.openFolder') }}
        </button>
      </div>
      <div class="track">
        <div class="fill" :class="task.status" :style="{ width: `${Math.min(task.percent ?? 0, 100)}%` }" />
      </div>
      <div class="meta">
        <span>{{ (task.percent ?? 0).toFixed(1) }}%</span>
        <span v-if="task.speedBps">{{ formatBytes(task.speedBps) }}/s</span>
        <span v-if="task.etaSec !== null">ETA {{ formatDuration(task.etaSec) }}</span>
        <span v-if="task.totalBytes">
          {{ formatBytes(task.downloadedBytes) }} / {{ formatBytes(task.totalBytes) }}
        </span>
      </div>
    </article>
  </section>
</template>

<style scoped>
.list { display: flex; flex-direction: column; gap: 10px; }
.caption { margin: 0; color: var(--muted); font-size: 12px; }
.row { display: flex; flex-direction: column; gap: 6px; }
.head { display: flex; align-items: center; gap: 8px; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; }
.stat { font-size: 12px; color: var(--muted); }
.stat.done { color: var(--ok); }
.stat.failed { color: var(--bad); }
.stat.interrupted { color: var(--muted); }
.track { height: 4px; border-radius: 2px; background: var(--line); overflow: hidden; }
.fill { height: 100%; background: var(--accent); transition: width .2s linear; }
.fill.done { background: var(--ok); }
.fill.failed, .fill.cancelled { background: var(--bad); }
.meta { display: flex; gap: 12px; font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--bad); color: var(--bad); }
</style>
