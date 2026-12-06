<script setup lang="ts">
import { useI18n } from 'vue-i18n'

defineProps<{ outDir: string; disabled: boolean; busy: boolean }>()
const emit = defineEmits<{ 'update:outDir': [string]; start: [] }>()

const { t } = useI18n()
</script>

<template>
  <div class="bar">
    <label class="field">
      <span class="caption">{{ t('download.outputDir') }}</span>
      <input
        :value="outDir"
        spellcheck="false"
        :placeholder="t('download.outputDir')"
        @input="emit('update:outDir', ($event.target as HTMLInputElement).value)"
      />
    </label>
    <button :disabled="disabled || busy || !outDir.trim()" @click="emit('start')">
      {{ busy ? t('tools.checking') : t('download.start') }}
    </button>
  </div>
</template>

<style scoped>
.bar { display: flex; align-items: flex-end; gap: 10px; }
.field { flex: 1; display: flex; flex-direction: column; gap: 4px; min-width: 0; }
.caption { color: var(--muted); font-size: 12px; }
input {
  background: var(--bg); color: var(--text); border: 1px solid var(--line);
  border-radius: 8px; padding: 7px 10px; font: inherit; font-size: 13px; user-select: text;
}
input:focus { outline: none; border-color: var(--accent); }
button {
  background: var(--accent); color: var(--on-accent); border: 0; border-radius: 8px;
  padding: 8px 18px; font: inherit; font-weight: 500; cursor: pointer;
}
button:disabled { opacity: .5; cursor: default; }
</style>
