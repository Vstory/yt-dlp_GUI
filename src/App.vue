<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { t, locale } = useI18n()

function toggleLocale() {
  const next = locale.value === 'en' ? 'zh-CN' : 'en'
  locale.value = next
  localStorage.setItem('locale', next)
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

    <section class="card">
      <p class="muted">{{ t('media.empty') }}</p>
    </section>
  </main>
</template>

<style scoped>
.shell { display: flex; flex-direction: column; gap: 16px; padding: 20px; height: 100%; }
header { display: flex; align-items: flex-start; justify-content: space-between; }
h1 { margin: 0; font-size: 18px; font-weight: 600; }
.sub { margin: 4px 0 0; color: var(--muted); font-size: 13px; }
.card { flex: 1; background: var(--panel); border: 1px solid var(--line); border-radius: 10px; padding: 16px; }
.muted { color: var(--muted); margin: 0; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
</style>
