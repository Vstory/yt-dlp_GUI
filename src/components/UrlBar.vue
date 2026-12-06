<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { readText } from '@tauri-apps/plugin-clipboard-manager'

const props = defineProps<{ modelValue: string; loading: boolean; disabled: boolean }>()
const emit = defineEmits<{
  'update:modelValue': [string]
  probe: []
  pasted: [string]
  'paste-miss': []
}>()

const { t } = useI18n()

/** Share text usually wraps the link in a title; take the first URL instead of the whole clipboard. */
function extractUrl(text: string): string {
  const hit = text.match(/https?:\/\/[^\s"'<>]+/i)
  return hit ? hit[0].replace(/[),.;:\]]+$/, '') : ''
}

/**
 * Offers what is on the clipboard when the window comes back to the front. Filling the field is all
 * it does — probing stays a deliberate click, because a request the user never asked for is a bad
 * surprise on every alt-tab.
 */
let offered = ''

async function autofill() {
  if (props.modelValue.trim()) return
  try {
    const url = extractUrl((await readText()) ?? '')
    // Clearing the field on purpose must not bring the same text straight back.
    if (!url || url === offered) return
    offered = url
    emit('update:modelValue', url)
  } catch {
    // No clipboard access: nothing to offer, and nothing worth telling the user.
  }
}

onMounted(() => {
  void autofill()
  window.addEventListener('focus', autofill)
})
onBeforeUnmount(() => window.removeEventListener('focus', autofill))

async function paste() {
  try {
    const url = extractUrl((await readText()) ?? '')
    if (url) emit('pasted', url)
    else emit('paste-miss')
  } catch {
    emit('paste-miss')
  }
}
</script>

<template>
  <div class="row">
    <input
      :value="modelValue"
      type="url"
      spellcheck="false"
      :placeholder="t('url.placeholder')"
      :aria-label="t('url.label')"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      @keyup.enter="emit('probe')"
    />
    <button class="paste" :disabled="loading" @click="paste">{{ t('url.paste') }}</button>
    <button :disabled="loading || disabled || !modelValue.trim()" @click="emit('probe')">
      {{ loading ? t('media.fetching') : t('url.probe') }}
    </button>
  </div>
</template>

<style scoped>
.row { display: flex; gap: 8px; }
input {
  flex: 1; min-width: 0; background: var(--panel); color: var(--text);
  border: 1px solid var(--line); border-radius: 8px; padding: 8px 12px;
  font: inherit; user-select: text;
}
input:focus { outline: none; border-color: var(--accent); }
button {
  background: var(--accent); color: var(--on-accent); border: 0; border-radius: 8px;
  padding: 8px 16px; font: inherit; font-weight: 500; cursor: pointer;
}
button:disabled { opacity: .5; cursor: default; }
.paste {
  background: transparent; color: var(--text); border: 1px solid var(--line);
}
.paste:hover:not(:disabled) { border-color: var(--accent); }
</style>
