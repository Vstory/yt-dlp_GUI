<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { FormatInfo } from '../types'
import { formatBytes } from '../lib/format'
import { PRESETS } from '../lib/formats'

defineProps<{ formats: FormatInfo[]; modelValue: string }>()
const emit = defineEmits<{ 'update:modelValue': [string] }>()

const { t } = useI18n()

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
    <label v-for="p in PRESETS" :key="p.key" class="row">
      <input type="radio" :checked="modelValue === p.key" @change="emit('update:modelValue', p.key)" />
      <span>{{ t(p.labelKey, { h: p.height ?? '' }) }}</span>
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
.row:hover { background: var(--bg); }
.row input { accent-color: var(--accent); margin: 0; }
.mono { font-family: ui-monospace, Consolas, monospace; font-size: 12px; }
.note { color: var(--muted); font-size: 12px; }
</style>
