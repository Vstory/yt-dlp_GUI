/**
 * Renders the config card with fake props, so the real browser can be asked what the block drawers
 * measure. Not part of the build: vite only takes `index.html` as its entry.
 */
import { createApp, h } from 'vue'
import { createI18n } from 'vue-i18n'
import ConfigCard from '../components/ConfigCard.vue'
import { defaults } from '../lib/derive'
import en from '../locales/en.json'
import zhCN from '../locales/zh-CN.json'
import '../styles/main.css'

const i18n = createI18n({
  legacy: false,
  locale: new URLSearchParams(location.search).get('locale') ?? 'en',
  fallbackLocale: 'en',
  messages: { en, 'zh-CN': zhCN },
})

createApp({
  render: () =>
    h(ConfigCard, {
      layout: null,
      options: {},
      derived: defaults,
      error: null,
      invalid: [],
      focus: null,
    }),
})
  .use(i18n)
  .mount('#app')
