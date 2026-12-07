<script setup lang="ts">
import { ref } from 'vue'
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
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.config') }}</h1>
      <!-- One switch for all seven groups, on the page's own title line: repeating it in every
           group header would make the row of headers noisier than the list it is hiding. -->
      <button class="ghost" @click="card?.toggleAll()">
        {{ card?.allShut ? t('config.expandAll') : t('config.collapseAll') }}
      </button>
    </header>

    <ConfigCard
      ref="card"
      :layout="configLayout"
      :options="ytdlpOptions"
      :derived="configDerived"
      :state="configState"
      :error="configError"
      :invalid="configInvalid"
      :focus="configFocus"
      @update="setOption"
      @update-derived="setDerived"
      @import="importOpen = true"
    />

    <ImportDialog :open="importOpen" @close="importOpen = false" />
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 14px; padding: 18px 20px; height: 100%; overflow: auto; }
.head { display: flex; align-items: center; gap: 10px; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
.ghost {
  margin-left: auto;
  background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font: inherit; font-size: 11px; cursor: pointer;
}
.ghost:hover { color: var(--text); border-color: var(--accent); }
</style>
