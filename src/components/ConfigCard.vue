<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import OptionRow from './OptionRow.vue'
import { groups, rows, rowsOf } from '../lib/options'
import type { ManagedKey, OptionValue, YtdlpOptions } from '../lib/options'
import type { ConfigLayout, WriteState } from '../composables/useConfig'

const props = defineProps<{
  layout: ConfigLayout | null
  options: YtdlpOptions
  state: WriteState
  errorCode: string | null
}>()
const emit = defineEmits<{
  update: [key: ManagedKey, value: OptionValue | null]
  import: []
}>()

const { t } = useI18n()

const stateText = computed(() => {
  if (!props.layout) return ''
  switch (props.state) {
    case 'pending':
    case 'saving':
      return t('config.state.saving')
    case 'saved':
      return t('config.state.saved')
    case 'failed':
      return t('config.state.failed')
    default:
      return ''
  }
})
</script>

<template>
  <section class="card">
    <header class="head">
      <div class="title">
        <h2>{{ t('config.title') }}</h2>
        <span v-if="stateText" class="state" :class="state">{{ stateText }}</span>
      </div>
      <button class="ghost small" @click="emit('import')">{{ t('config.import.open') }}</button>
    </header>

    <p v-if="layout" class="conf" :title="layout.confPath">
      {{ t('config.conf') }}<code>{{ layout.confPath }}</code>
    </p>
    <p v-if="layout?.fellBack" class="warn">{{ t('config.fellBack', { dir: layout.dataDir }) }}</p>
    <p v-if="errorCode" class="warn">{{ t(`error.${errorCode}`) }}</p>

    <div v-for="group in groups" :key="group" class="group">
      <h3>{{ t(`config.group.${group}`) }}</h3>
      <OptionRow
        v-for="key in rowsOf(group)"
        :key="key"
        :option-key="key"
        :spec="rows[key]"
        :value="options[key]"
        @update="(value) => emit('update', key, value)"
      />
    </div>
  </section>
</template>

<style scoped>
.card {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 14px 16px; display: flex; flex-direction: column; gap: 10px;
}
.head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.title { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
h2 { margin: 0; font-size: 13px; font-weight: 600; }
h3 {
  margin: 0; font-size: 11px; font-weight: 600; text-transform: uppercase;
  letter-spacing: .04em; color: var(--muted);
}
.group { display: flex; flex-direction: column; gap: 6px; }
.state { font-size: 11px; color: var(--muted); }
.state.failed { color: var(--bad); }
.conf {
  margin: 0; font-size: 12px; color: var(--muted); display: flex; gap: 6px;
  min-width: 0; overflow: hidden;
}
.conf code {
  font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.warn { margin: 0; font-size: 12px; color: var(--accent); }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font-size: 12px; cursor: pointer;
}
.ghost:hover { border-color: var(--accent); }
</style>
