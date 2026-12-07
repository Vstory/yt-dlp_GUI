<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import ConfigCard from '../components/ConfigCard.vue'
import ImportDialog from '../components/ImportDialog.vue'
import { useConfig } from '../composables/useConfig'

const { t } = useI18n()
const {
  options: ytdlpOptions,
  derived: configDerived,
  layout: configLayout,
  state: configState,
  error: configError,
  invalid: configInvalid,
  focusKey: configFocus,
  setOption,
  setDerived,
} = useConfig()

const importOpen = ref(false)
const card = ref<InstanceType<typeof ConfigCard> | null>(null)

const stateText = computed(() => {
  if (!configLayout.value) return ''
  switch (configState.value) {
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
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.config') }}</h1>
      <span v-if="stateText" class="state" :class="configState">{{ stateText }}</span>

      <!-- The path sits on the title line: it is a fact about the page, not a row of the panel. -->
      <p v-if="configLayout" class="conf" :title="configLayout.confPath">
        <code>{{ configLayout.confPath }}</code>
      </p>

      <!-- One switch for all seven groups, on the page's own title line: repeating it in every
           group header would make the row of headers noisier than the list it is hiding. -->
      <button class="ghost" @click="card?.toggleAll()">
        {{ card?.allShut ? t('config.expandAll') : t('config.collapseAll') }}
      </button>
      <button class="ghost" @click="importOpen = true">{{ t('config.import.open') }}</button>
    </header>

    <ConfigCard
      ref="card"
      :layout="configLayout"
      :options="ytdlpOptions"
      :derived="configDerived"
      :error="configError"
      :invalid="configInvalid"
      :focus="configFocus"
      @update="setOption"
      @update-derived="setDerived"
    />

    <ImportDialog :open="importOpen" @close="importOpen = false" />
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 12px; padding: 18px 20px; height: 100%; overflow: auto; }
.head { display: flex; align-items: center; gap: 8px; min-width: 0; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
.state { font-size: 11px; color: var(--muted); }
.state.failed { color: var(--bad); }
/* Capped and elided: a long install path must not push the two buttons off the line. */
.conf {
  margin: 0 0 0 auto; min-width: 0; max-width: 40%;
  background: var(--panel); border: 1px solid var(--line); border-radius: 999px;
  padding: 1px 10px; overflow: hidden;
}
.conf code {
  font: 11px/1.6 ui-monospace, Consolas, monospace; color: var(--muted);
  display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  direction: rtl; text-align: left; user-select: text;
}
.ghost {
  flex: 0 0 auto;
  background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font: inherit; font-size: 11px; cursor: pointer;
}
.ghost:hover { color: var(--text); border-color: var(--accent); }
</style>
