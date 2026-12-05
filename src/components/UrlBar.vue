<script setup lang="ts">
import { useI18n } from 'vue-i18n'

defineProps<{ modelValue: string; loading: boolean; disabled: boolean }>()
const emit = defineEmits<{ 'update:modelValue': [string]; probe: [] }>()

const { t } = useI18n()
</script>

<template>
  <div class="row">
    <input
      :value="modelValue"
      type="url"
      spellcheck="false"
      :placeholder="t('url.placeholder')"
      :aria-label="t('url.label')"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      @keyup.enter="emit('probe')"
    />
    <button :disabled="loading || disabled || !modelValue.trim()" @click="emit('probe')">
      {{ loading ? t('media.fetching') : t('url.probe') }}
    </button>
  </div>
</template>

<style scoped>
.row { display: flex; gap: 8px; }
input {
  flex: 1; min-width: 0; background: var(--panel); color: var(--text);
  border: 1px solid var(--line); border-radius: 8px; padding: 8px 12px;
  font: inherit; user-select: text;
}
input:focus { outline: none; border-color: var(--accent); }
button {
  background: var(--accent); color: #fff; border: 0; border-radius: 8px;
  padding: 8px 16px; font: inherit; font-weight: 500; cursor: pointer;
}
button:disabled { opacity: .5; cursor: default; }
</style>
