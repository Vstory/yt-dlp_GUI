<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { clockOf } from '../../lib/logs'
import type { LogEntry } from '../../lib/logs'

const props = defineProps<{ entries: LogEntry[]; autoScroll: boolean; empty: string }>()

const { t } = useI18n()

const box = ref<HTMLElement | null>(null)

/**
 * Follows the tail only while the user is at it. Scrolling back to read something is a deliberate
 * act, and yanking the view to the bottom once a second would undo it.
 */
watch(
  () => props.entries.length,
  async () => {
    if (!props.autoScroll) return
    await nextTick()
    if (box.value) box.value.scrollTop = box.value.scrollHeight
  },
)
</script>

<template>
  <div ref="box" class="list">
    <p v-if="!entries.length" class="empty">{{ empty }}</p>
    <!-- Long lines scroll sideways rather than wrap: when reading a traceback, the alignment of
         what follows matters more than seeing the end of one long argument. -->
    <div v-for="(entry, index) in entries" :key="`${entry.at}-${index}`" class="line" :class="[entry.level, entry.source]">
      <span class="at">{{ clockOf(entry.at) }}</span>
      <span class="level" :class="entry.level">{{ entry.level ? t(`log.level.${entry.level}`) : t('log.level.other') }}</span>
      <span class="source">{{ entry.source === 'gui' ? 'gui' : 'yt-dlp' }}</span>
      <span class="text">{{ entry.text }}</span>
    </div>
  </div>
</template>

<style scoped>
.list {
  flex: 1; min-height: 0; overflow: auto;
  background: var(--bg); border: 1px solid var(--line); border-radius: 8px;
  padding: 8px 10px; font: 12px/1.7 ui-monospace, Consolas, monospace;
}
.empty { margin: 8px; color: var(--muted); font-family: inherit; }
.line {
  display: grid;
  grid-template-columns: 66px 60px 54px minmax(0, 1fr);
  gap: 10px;
  white-space: pre;
  min-width: max-content;
}
.line:hover { background: var(--panel); }
.at { color: var(--muted); user-select: text; }
/* A yt-dlp line gets a stripe on the left of its source cell: one glance tells whose line it is. */
.source {
  color: var(--muted); user-select: text;
  border-left: 2px solid transparent; padding-left: 6px;
}
.line.ytdlp .source { border-left-color: var(--accent); }
.text { color: var(--text); user-select: text; }
/* Debug is the noise floor: readable when looked at, out of the way otherwise. */
.line.debug .text,
.line.debug .at { opacity: .62; }
.level { text-transform: uppercase; letter-spacing: .02em; user-select: text; }
.level.error { color: var(--bad); }
.level.warn { color: var(--accent); }
.level.info, .level.debug, .level.other { color: var(--muted); }
</style>
