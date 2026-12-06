import { createApp } from 'vue'
import { createI18n } from 'vue-i18n'
import App from './App.vue'
import en from './locales/en.json'
import zhCN from './locales/zh-CN.json'
import './styles/main.css'
import { opensEditMenu } from './lib/contextMenu'

// WebView2 默认给每个页面配一套浏览器菜单（返回 / 刷新 / 另存为 / 打印 / 更多工具）。
// 快捷键那半边由 tauri.conf.json 的 browserAcceleratorKeys 关掉，这里只管菜单；
// 文本区放行，否则输入框里的剪切复制粘贴一起没了。
if (import.meta.env.PROD) {
  document.addEventListener('contextmenu', (event) => {
    if (!opensEditMenu(event.target)) event.preventDefault()
  })
}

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
