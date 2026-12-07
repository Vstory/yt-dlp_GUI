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
  focusKey: configFocus,
  setOption,
  setDerived,
} = useConfig()

const importOpen = ref(false)
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.config') }}</h1>
    </header>

    <ConfigCard
      :layout="configLayout"
      :options="ytdlpOptions"
      :derived="configDerived"
      :state="configState"
      :error="configError"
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
.head { display: flex; align-items: center; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
</style>
