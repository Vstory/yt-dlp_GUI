<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { ToolInfo, ToolsStatus } from '../types'

defineProps<{ status: ToolsStatus | null; checking: boolean }>()
defineEmits<{ recheck: [] }>()

const { t } = useI18n()

/** `2.9.8` alone does not say which runtime answered; `v22.11.0` is not obvious either. */
const RUNTIME_NAMES: Record<string, string> = { deno: 'Deno', node: 'Node.js' }

function display(info: ToolInfo | null): string {
  if (!info) return ''
  const label = info.name ? RUNTIME_NAMES[info.name] : undefined
  return label ? `${label} ${info.version ?? '?'}` : (info.version ?? '?')
}

const rows = [
  { key: 'ytdlp', label: 'tools.ytdlp', href: 'https://github.com/yt-dlp/yt-dlp#installation' },
  { key: 'ffmpeg', label: 'tools.ffmpeg', href: 'https://ffmpeg.org/download.html' },
  { key: 'jsRuntime', label: 'tools.jsRuntime', href: 'https://deno.land/' },
] as const

function info(status: ToolsStatus | null, key: (typeof rows)[number]['key']): ToolInfo | null {
  return status ? status[key] : null
}
</script>

<template>
  <section class="bar">
    <span class="caption">{{ t('tools.label') }}</span>
    <span v-for="row in rows" :key="row.key" class="badge" :class="{ ok: info(status, row.key)?.found }">
      <i class="dot" />
      <b>{{ t(row.label) }}</b>
      <template v-if="checking">{{ t('tools.checking') }}</template>
      <template v-else-if="info(status, row.key)?.found">{{ display(info(status, row.key)) }}</template>
      <template v-else>
        <a :href="row.href" target="_blank" rel="noreferrer">{{ t('tools.missing') }}</a>
      </template>
    </span>
    <button class="ghost" :disabled="checking" @click="$emit('recheck')">{{ t('tools.recheck') }}</button>
    <p v-if="status && !status.ytdlp.found" class="hint">{{ t('tools.missingHint') }}</p>
  </section>
</template>

<style scoped>
.bar { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.caption { color: var(--muted); font-size: 12px; }
.badge {
  display: inline-flex; align-items: center; gap: 6px;
  background: var(--panel); border: 1px solid var(--line); border-radius: 999px;
  padding: 3px 10px; font-size: 12px;
}
.badge b { font-weight: 500; }
.dot { width: 7px; height: 7px; border-radius: 50%; background: var(--bad); }
.badge.ok .dot { background: var(--ok); }
.badge a { color: var(--bad); text-decoration: none; }
.badge a:hover { text-decoration: underline; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 3px 10px; cursor: pointer; font-size: 12px;
}
.ghost:disabled { opacity: .5; cursor: default; }
.hint { flex-basis: 100%; margin: 0; color: var(--muted); font-size: 12px; }
</style>
