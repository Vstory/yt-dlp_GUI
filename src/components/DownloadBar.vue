<script setup lang="ts">
import { useI18n } from 'vue-i18n'

defineProps<{ disabled: boolean; busy: boolean }>()
const emit = defineEmits<{ start: [] }>()

const { t } = useI18n()
</script>

<template>
  <div class="bar">
    <button :disabled="disabled || busy" @click="emit('start')">
      {{ busy ? t('tools.checking') : t('download.start') }}
    </button>
  </div>
</template>

<style scoped>
.bar { display: flex; justify-content: flex-end; }
button {
  background: var(--accent); color: var(--on-accent); border: 0; border-radius: 8px;
  padding: 8px 18px; font: inherit; font-weight: 500; cursor: pointer;
}
button:disabled { opacity: .5; cursor: default; }
</style>
