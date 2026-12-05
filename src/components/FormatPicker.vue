<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import type { FormatInfo } from '../types'
import { formatBytes } from '../lib/format'

defineProps<{ formats: FormatInfo[]; modelValue: string }>()
const emit = defineEmits<{ 'update:modelValue': [string] }>()

const { t } = useI18n()

const presets = computed(() => [
  { key: 'best', label: t('format.best') },
  { key: 'audio', label: t('format.audioOnly') },
  { key: '1080', label: t('format.upTo', { h: 1080 }) },
  { key: '720', label: t('format.upTo', { h: 720 }) },
])

function detail(f: FormatInfo): string {
  const parts = [f.ext, f.formatId, f.resolution, formatBytes(f.filesize)]
  if (f.vcodec === 'none') parts.push(t('format.audioTag'))
  else if (f.acodec === 'none') parts.push(t('format.videoTag'))
  return parts.filter(Boolean).join(' · ')
}
</script>

<template>
  <section class="picker">
    <p class="caption">{{ t('format.label') }}</p>
    <label v-for="p in presets" :key="p.key" class="row">
      <input
        type="radio"
        :checked="modelValue === p.key"
        @change="emit('update:modelValue', p.key)"
      />
      <span>{{ p.label }}</span>
    </label>

    <template v-if="formats.length">
      <p class="caption sub">{{ t('format.specific') }}</p>
      <label v-for="f in formats" :key="f.formatId" class="row">
        <input
          type="radio"
          :checked="modelValue === f.formatId"
          @change="emit('update:modelValue', f.formatId)"
        />
        <span class="mono">{{ detail(f) }}</span>
        <span v-if="f.note" class="note">{{ f.note }}</span>
      </label>
    </template>
  </section>
</template>

<style scoped>
.picker { display: flex; flex-direction: column; gap: 2px; }
.caption { margin: 0 0 6px; color: var(--muted); font-size: 12px; }
.caption.sub { margin-top: 10px; }
.row {
  display: flex; align-items: center; gap: 8px; padding: 4px 6px;
  border-radius: 6px; font-size: 13px; cursor: pointer;
}
.row:hover { background: var(--panel); }
.row input { accent-color: var(--accent); margin: 0; }
.mono { font-family: ui-monospace, Consolas, monospace; font-size: 12px; }
.note { color: var(--muted); font-size: 12px; }
</style>
