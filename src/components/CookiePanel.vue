<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { readText } from '@tauri-apps/plugin-clipboard-manager'
import { useCookies } from '../composables/useCookies'

const props = defineProps<{ open: boolean; domainHint: string }>()
const emit = defineEmits<{ close: [] }>()

const { t } = useI18n()
const { files, directory, refresh, save, read, remove, openDir } = useCookies()

const domain = ref('')
const raw = ref('')
const error = ref('')
const notice = ref('')
const busy = ref(false)

watch(
  () => props.open,
  async (open) => {
    if (!open) return
    await refresh()
    domain.value = props.domainHint
    raw.value = ''
    error.value = ''
    notice.value = ''
  },
)

/** Reported before saving: a paste that will vanish into an empty file must not look successful. */
const detected = computed(() => {
  const text = raw.value.trim()
  if (!text) return ''
  if (text.startsWith('[') || text.startsWith('{')) return t('cookies.fmtJson')
  if (text.split('\n').some((line) => line.split('\t').length >= 7)) return t('cookies.fmtNetscape')
  return t('cookies.fmtHeader')
})

function reason(err: unknown): string {
  const text = typeof err === 'string' ? err : String(err)
  const detail = text.includes('|') ? text.slice(text.indexOf('|') + 1) : text
  return detail.trim() || text
}

async function fromClipboard() {
  try {
    raw.value = (await readText()) ?? ''
  } catch {
    error.value = t('cookies.readFail')
  }
}

async function submit() {
  busy.value = true
  error.value = ''
  notice.value = ''
  try {
    const result = await save(domain.value, raw.value)
    notice.value = t('cookies.saved', { n: result.count, name: `${result.domain}_cookies.txt` })
    raw.value = ''
  } catch (err) {
    error.value = reason(err)
  } finally {
    busy.value = false
  }
}

async function edit(target: string) {
  domain.value = target
  notice.value = ''
  error.value = ''
  try {
    raw.value = await read(target)
  } catch (err) {
    error.value = reason(err)
  }
}

async function drop(target: string) {
  if (!confirm(t('cookies.confirmDelete', { name: `${target}_cookies.txt` }))) return
  try {
    await remove(target)
  } catch (err) {
    error.value = reason(err)
  }
}
</script>

<template>
  <div v-if="open" class="overlay" @click.self="emit('close')">
    <section class="panel">
      <header>
        <h2>{{ t('cookies.title') }}</h2>
        <button class="ghost" @click="emit('close')">{{ t('cookies.close') }}</button>
      </header>

      <p class="dir">
        <span class="caption">{{ t('cookies.dir') }}</span>
        <code>{{ directory || '—' }}</code>
        <button class="ghost small" @click="openDir">{{ t('cookies.openDir') }}</button>
      </p>

      <ul v-if="files.length" class="list">
        <li v-for="file in files" :key="file.domain">
          <div class="name">
            <b>{{ file.domain }}_cookies.txt</b>
            <span class="muted">{{ t('cookies.count', { n: file.count }) }}</span>
          </div>
          <div class="actions">
            <button class="ghost small" @click="edit(file.domain)">{{ t('cookies.edit') }}</button>
            <button class="ghost small danger" @click="drop(file.domain)">{{ t('cookies.delete') }}</button>
          </div>
        </li>
      </ul>
      <p v-else class="muted empty">{{ t('cookies.empty') }}</p>

      <div class="form">
        <label class="field">
          <span class="caption">{{ t('cookies.domain') }}</span>
          <input v-model="domain" spellcheck="false" placeholder="youtube.com" />
        </label>
        <label class="field">
          <span class="caption">
            {{ t('cookies.content') }}
            <button class="ghost small" type="button" @click="fromClipboard">{{ t('cookies.clipboard') }}</button>
          </span>
          <textarea v-model="raw" spellcheck="false" rows="5" :placeholder="t('cookies.placeholder')" />
        </label>
        <p v-if="detected" class="muted">{{ t('cookies.detected', { fmt: detected }) }}</p>
        <p v-if="error" class="error">{{ error }}</p>
        <p v-if="notice" class="ok">{{ notice }}</p>
        <button class="primary" :disabled="busy || !domain.trim() || !raw.trim()" @click="submit">
          {{ t('cookies.save') }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  position: fixed; inset: 0; background: rgba(0, 0, 0, .55);
  display: flex; align-items: center; justify-content: center; padding: 24px; z-index: 20;
}
.panel {
  width: min(720px, 100%); max-height: 100%; overflow: auto;
  background: var(--bg); border: 1px solid var(--line); border-radius: 12px;
  padding: 18px; display: flex; flex-direction: column; gap: 14px;
}
header { display: flex; align-items: center; justify-content: space-between; }
h2 { margin: 0; font-size: 15px; font-weight: 600; }
.dir { display: flex; align-items: center; gap: 8px; margin: 0; min-width: 0; }
.dir code {
  flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  background: var(--panel); border: 1px solid var(--line); border-radius: 6px;
  padding: 5px 8px; font-size: 12px; user-select: text;
}
.caption { color: var(--muted); font-size: 12px; display: inline-flex; align-items: center; gap: 8px; }
.list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
.list li {
  display: flex; align-items: center; justify-content: space-between; gap: 10px;
  background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 8px 10px;
}
.name { display: flex; align-items: baseline; gap: 10px; min-width: 0; }
.name b { font-weight: 500; font-size: 13px; }
.actions { display: flex; gap: 6px; }
.empty { margin: 0; }
.form { display: flex; flex-direction: column; gap: 10px; border-top: 1px solid var(--line); padding-top: 14px; }
.field { display: flex; flex-direction: column; gap: 4px; }
input, textarea {
  background: var(--panel); color: var(--text); border: 1px solid var(--line);
  border-radius: 8px; padding: 7px 10px; font: inherit; font-size: 13px; user-select: text;
}
textarea { resize: vertical; font-family: ui-monospace, monospace; }
input:focus, textarea:focus { outline: none; border-color: var(--accent); }
button { font: inherit; cursor: pointer; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
.ghost.small { padding: 2px 8px; }
.ghost.danger:hover { border-color: var(--bad); color: var(--bad); }
.primary {
  align-self: flex-end; background: var(--accent); color: #fff; border: 0;
  border-radius: 8px; padding: 8px 18px; font-weight: 500;
}
.primary:disabled { opacity: .5; cursor: default; }
.muted { color: var(--muted); font-size: 12px; margin: 0; }
.error { color: var(--bad); font-size: 12px; margin: 0; }
.ok { color: var(--ok); font-size: 12px; margin: 0; }
</style>
