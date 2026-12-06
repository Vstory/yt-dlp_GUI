<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { ConfigFile } from '../composables/useConfig'

const props = defineProps<{ exe: string | null; files: ConfigFile[]; loading: boolean; loaded: boolean }>()
const emit = defineEmits<{ recheck: []; convert: [path: string] }>()

const { t } = useI18n()
const open = ref(false)
</script>

<template>
  <section class="card">
    <div class="head">
      <button class="toggle" @click="open = !open">
        <span>{{ open ? '▾' : '▸' }}</span>
        {{ t('config.title') }}
        <em v-if="files.length">({{ files.length }})</em>
      </button>
      <button class="ghost small" :disabled="loading" @click="emit('recheck')">
        {{ loading ? t('config.checking') : t('config.recheck') }}
      </button>
    </div>

    <p v-if="exe" class="exe" :title="exe">{{ t('config.exe', { path: exe }) }}</p>

    <p v-if="!files.length" class="muted">
      {{ loaded ? t('config.none') : t('config.checking') }}
    </p>

    <template v-if="open">
      <article v-for="file in files" :key="file.path" class="file">
        <div class="meta">
          <span class="tag">{{ t(`config.label.${file.label}`) }}</span>
          <code class="path" :title="file.path">{{ file.path }}</code>
          <span class="enc" :class="{ odd: file.converted || file.problem }">{{ file.encoding }}</span>
          <span v-if="file.converted" class="enc ok">{{ t('config.converted') }}</span>
          <button
            v-if="file.problem"
            class="ghost small"
            :disabled="loading"
            :title="t('config.retryHint')"
            @click="emit('convert', file.path)"
          >
            {{ t('config.retry') }}
          </button>
        </div>
        <p v-if="file.problem" class="muted warn">{{ t('config.problem', { err: file.problem }) }}</p>
        <pre v-if="file.entries.length" class="entries">{{ file.entries.join('\n') }}</pre>
        <p v-else class="muted">{{ t('config.empty') }}</p>
      </article>
    </template>
  </section>
</template>

<style scoped>
.card { display: flex; flex-direction: column; gap: 8px; }
.head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.toggle {
  display: inline-flex; align-items: center; gap: 6px; background: transparent; border: 0;
  color: var(--muted); font: inherit; font-size: 12px; cursor: pointer; padding: 0;
}
.toggle:hover { color: var(--text); }
.toggle em { font-style: normal; opacity: .7; }
.file {
  background: var(--panel); border: 1px solid var(--line); border-radius: 8px;
  padding: 8px 10px; display: flex; flex-direction: column; gap: 6px;
}
.meta { display: flex; align-items: center; gap: 8px; min-width: 0; }
.tag {
  flex: none; font-size: 11px; color: var(--on-accent); background: var(--accent);
  border-radius: 4px; padding: 1px 6px;
}
.path {
  min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text); user-select: text;
}
.enc {
  flex: none; font-size: 11px; color: var(--muted); border: 1px solid var(--line);
  border-radius: 4px; padding: 0 5px; line-height: 1.5;
}
.enc.odd { color: var(--accent); border-color: var(--accent); }
.enc.ok { color: var(--muted); border-style: dashed; }
.muted.warn { color: var(--accent); }
.entries {
  margin: 0; max-height: 130px; overflow: auto; background: var(--bg);
  border: 1px solid var(--line); border-radius: 6px; padding: 8px;
  font: 12px/1.5 ui-monospace, Consolas, monospace; white-space: pre-wrap;
  word-break: break-all; user-select: text; color: var(--text);
}
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font-size: 12px; cursor: pointer;
}
.ghost:hover { border-color: var(--accent); }
.ghost:disabled { opacity: .5; cursor: default; }
.muted { margin: 0; color: var(--muted); font-size: 12px; }
.exe {
  margin: 0; color: var(--muted); font-size: 12px; min-width: 0;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font-family: ui-monospace, Consolas, monospace; user-select: text;
}
</style>
