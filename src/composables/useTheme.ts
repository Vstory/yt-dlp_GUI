import { ref, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

/** `system` defers to the OS; the other two are explicit and win over it. */
export type ThemeChoice = 'system' | 'light' | 'dark'

const STORAGE_KEY = 'themeChoice'
const QUERY = '(prefers-color-scheme: dark)'

function read(): ThemeChoice {
  const stored = localStorage.getItem(STORAGE_KEY)
  return stored === 'light' || stored === 'dark' ? stored : 'system'
}

const choice = ref<ThemeChoice>(read())

/**
 * Resolved in JS rather than with a second `@media` block: one dark palette in the stylesheet beats
 * two copies that can drift, and `data-theme` is what `:root[data-theme='dark']` reads.
 */
function resolved(): 'light' | 'dark' {
  if (choice.value !== 'system') return choice.value
  return window.matchMedia(QUERY).matches ? 'dark' : 'light'
}

function apply() {
  const next = resolved()
  document.documentElement.dataset.theme = next
  // The title bar is drawn by the OS, so the stylesheet alone leaves it light. `null` would mean
  // "follow the OS", which is wrong the moment the panel makes an explicit choice.
  void getCurrentWindow().setTheme(next).catch(() => {})
}

watch(choice, (value) => {
  localStorage.setItem(STORAGE_KEY, value)
  apply()
})

// Only matters while on `system`: an explicit choice must not flip when the OS does.
window.matchMedia(QUERY).addEventListener('change', () => {
  if (choice.value === 'system') apply()
})

export function useTheme() {
  apply()

  function cycle() {
    choice.value =
      choice.value === 'system' ? 'light' : choice.value === 'light' ? 'dark' : 'system'
  }

  return { choice, cycle }
}
