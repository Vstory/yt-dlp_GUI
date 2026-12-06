import { createApp } from 'vue'
import { createI18n } from 'vue-i18n'
import App from './App.vue'
import en from './locales/en.json'
import zhCN from './locales/zh-CN.json'
import './styles/main.css'

const saved = localStorage.getItem('locale')
const fallback = navigator.language.toLowerCase().startsWith('zh') ? 'zh-CN' : 'en'

createApp(App)
  .use(
    createI18n({
      legacy: false,
      locale: saved ?? fallback,
      fallbackLocale: 'en',
      messages: { en, 'zh-CN': zhCN },
    }),
  )
  .mount('#app')
