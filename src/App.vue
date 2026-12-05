<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import ToolStatusBar from './components/ToolStatusBar.vue'
import UrlBar from './components/UrlBar.vue'
import MediaCard from './components/MediaCard.vue'
import FormatPicker from './components/FormatPicker.vue'
import { useTools } from './composables/useTools'
import { useProbe } from './composables/useProbe'

const { t, te, locale } = useI18n()
const { status, checking, refresh } = useTools()
const { media, loading, errorCode, probe } = useProbe()

const url = ref('')
const selected = ref('best')

onMounted(refresh)

const errorText = computed(() => {
  const code = errorCode.value
  if (!code) return ''
  return te(`error.${code}`) ? t(`error.${code}`) : t('error.unknown')
})

function toggleLocale() {
  const next = locale.value === 'en' ? 'zh-CN' : 'en'
  locale.value = next
  localStorage.setItem('locale', next)
}

async function fetchInfo() {
  await probe(url.value)
  if (media.value) selected.value = 'best'
}
</script>

<template>
  <main class="shell">
    <header>
      <div>
        <h1>{{ t('app.title') }}</h1>
        <p class="sub">{{ t('app.subtitle') }}</p>
      </div>
      <button class="ghost" @click="toggleLocale">{{ locale === 'en' ? '中文' : 'EN' }}</button>
    </header>

    <ToolStatusBar :status="status" :checking="checking" @recheck="refresh" />

    <UrlBar
      v-model="url"
      :loading="loading"
      :disabled="status ? !status.ytdlp.found : false"
      @probe="fetchInfo"
    />

    <p v-if="errorText" class="error">{{ errorText }}</p>

    <section v-if="media" class="card">
      <MediaCard :media="media" />
      <FormatPicker v-model="selected" :formats="media.formats" />
    </section>
    <section v-else class="card empty">
      <p class="muted">{{ t('media.empty') }}</p>
    </section>
  </main>
</template>

<style scoped>
.shell { display: flex; flex-direction: column; gap: 14px; padding: 20px; height: 100%; overflow: auto; }
header { display: flex; align-items: flex-start; justify-content: space-between; }
h1 { margin: 0; font-size: 18px; font-weight: 600; }
.sub { margin: 4px 0 0; color: var(--muted); font-size: 13px; }
.card {
  flex: 1; background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 16px; display: flex; flex-direction: column; gap: 16px;
}
.card.empty { justify-content: center; }
.muted { color: var(--muted); margin: 0; }
.error { margin: 0; color: var(--bad); font-size: 13px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
</style>
