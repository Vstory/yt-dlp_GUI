<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { Task } from '../composables/useDownload'
import { formatBytes, formatDuration } from '../lib/format'

const props = defineProps<{ task: Task }>()
const emit = defineEmits<{
  cancel: [string]
  retry: [Task]
  remove: [string]
  'open-folder': [string]
}>()

const { t } = useI18n()

const percent = computed(() => Math.min(props.task.percent ?? 0, 100))
const isActive = computed(() => props.task.status === 'downloading')
const speed = computed(() =>
  isActive.value && props.task.speedBps ? `${formatBytes(props.task.speedBps)}/s` : '',
)
const eta = computed(() =>
  isActive.value && props.task.etaSec !== null && props.task.etaSec !== undefined
    ? formatDuration(props.task.etaSec)
    : '',
)
const size = computed(() =>
  props.task.totalBytes
    ? `${formatBytes(props.task.downloadedBytes)} / ${formatBytes(props.task.totalBytes)}`
    : props.task.downloadedBytes
      ? formatBytes(props.task.downloadedBytes)
      : '',
)
/** A cancelled task has no exit code worth showing; a failed one usually does. */
const reason = computed(() => {
  if (props.task.status === 'cancelled') return ''
  if (props.task.status === 'interrupted') return t('task.reasonInterrupted')
  if (props.task.status === 'failed' && props.task.exitCode)
    return t('task.reasonExit', { code: props.task.exitCode })
  return ''
})
</script>

<template>
  <article class="card" :class="task.status">
    <div class="bar" />
    <div class="lines">
      <div class="line1">
        <span class="name" :title="task.title">{{ task.title }}</span>
        <div class="actions">
          <button v-if="isActive" class="ghost" @click="emit('cancel', task.id)">
            {{ t('download.cancel') }}
          </button>
          <template v-else>
            <button v-if="task.url" class="ghost" @click="emit('retry', task)">
              {{ t('task.retry') }}
            </button>
            <button v-if="task.outPath" class="ghost" @click="emit('open-folder', task.outPath!)">
              {{ t('task.openFolder') }}
            </button>
            <button class="ghost danger" @click="emit('remove', task.id)">{{ t('task.remove') }}</button>
          </template>
        </div>
      </div>

      <div class="line2">
        <span class="pill">{{ t(`status.${task.status}`) }}</span>
        <span v-if="speed" class="meta">{{ speed }}</span>
        <span v-if="eta" class="meta">{{ t('task.eta', { time: eta }) }}</span>
        <span v-if="!isActive && size" class="meta">{{ size }}</span>
      </div>

      <div class="track">
        <div class="fill" :style="{ width: `${percent}%` }" />
      </div>

      <div class="line4">
        <span v-if="isActive">{{ Math.round(percent) }}% · {{ size }}</span>
        <span v-else-if="task.percent === 100 && size">{{ size }}</span>
        <span v-if="reason" class="reason">{{ reason }}</span>
      </div>
    </div>
  </article>
</template>

<style scoped>
.card {
  position: relative; display: flex; gap: 0; overflow: hidden;
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
}
/* Left edge carries the state colour: readable while scrolling without reading the pill. */
.bar { width: 3px; flex: none; background: var(--accent); }
.card.done .bar { background: var(--ok); }
.card.failed .bar { background: var(--bad); }
.card.cancelled .bar { background: var(--muted); }
.card.interrupted .bar { background: var(--warn); }

.lines { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 5px; padding: 10px 12px; }
.line1 { display: flex; align-items: center; gap: 8px; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; }
.actions { display: flex; gap: 6px; flex: none; }
.line2 { display: flex; align-items: center; gap: 10px; }
.pill {
  font-size: 11px; border-radius: 9px; padding: 1px 8px;
  color: var(--accent); background: color-mix(in srgb, var(--accent) 14%, transparent);
}
.card.done .pill { color: var(--ok); background: color-mix(in srgb, var(--ok) 14%, transparent); }
.card.failed .pill { color: var(--bad); background: color-mix(in srgb, var(--bad) 14%, transparent); }
.card.cancelled .pill { color: var(--muted); background: color-mix(in srgb, var(--muted) 14%, transparent); }
.card.interrupted .pill { color: var(--warn); background: color-mix(in srgb, var(--warn) 14%, transparent); }
.meta { font-size: 12px; color: var(--muted); font-variant-numeric: tabular-nums; }
.track { height: 6px; border-radius: 3px; background: var(--line); overflow: hidden; }
.fill { height: 100%; background: var(--accent); transition: width .2s linear; }
.card.done .fill { background: var(--ok); }
.card.failed .fill { background: var(--bad); }
.card.cancelled .fill { background: var(--muted); }
.card.interrupted .fill { background: var(--warn); }
.line4 {
  display: flex; gap: 12px; font-size: 12px; color: var(--muted);
  font-variant-numeric: tabular-nums; min-height: 16px;
}
.reason { color: var(--bad); }
.ghost {
  background: var(--bg); color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 10px; cursor: pointer; font: inherit; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
.ghost.danger:hover { border-color: var(--bad); color: var(--bad); }
</style>
