<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { readText } from '@tauri-apps/plugin-clipboard-manager'
import { invoke } from '@tauri-apps/api/core'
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
/** Domain we filled in ourselves; user typing clears it so we stop overwriting. */
const autoDomain = ref('')
/** Domain of the file being edited; empty while composing a new one. */
const editing = ref('')
const domains = ref<string[]>([])
const format = ref<'' | 'json' | 'netscape' | 'header'>('')
let inspectTimer: ReturnType<typeof setTimeout> | undefined

watch(
  () => props.open,
  async (open) => {
    if (!open) return
    await refresh()
    domain.value = props.domainHint
    raw.value = ''
    error.value = ''
    notice.value = ''
    autoDomain.value = ''
    domains.value = []
    editing.value = ''
  },
)

function guessFormat(text: string): '' | 'json' | 'netscape' | 'header' {
  const body = text.trim()
  if (!body) return ''
  if (body.startsWith('[') || body.startsWith('{')) return 'json'
  if (body.split('\n').some((line) => line.split('\t').length >= 7)) return 'netscape'
  return 'header'
}

// Instant guess keeps the UI responsive; the backend answer (authoritative, plus the domains)
// arrives once typing pauses.
watch(raw, (text) => {
  format.value = guessFormat(text)
  clearTimeout(inspectTimer)
  const body = text.trim()
  if (!body) {
    domains.value = []
    return
  }
  inspectTimer = setTimeout(async () => {
    try {
      const result = await invoke<{ format: 'json' | 'netscape' | 'header'; count: number; domains: string[] }>(
        'cookies_inspect',
        { raw: body },
      )
      format.value = result.format
      domains.value = result.domains
      const top = result.domains[0]
      if (top && (!domain.value.trim() || domain.value === autoDomain.value)) {
        domain.value = top
        autoDomain.value = top
      }
    } catch {
      // Unparseable input: keep the guess, report it on save.
    }
  }, 400)
})

const autoFilled = computed(() => domain.value.trim() !== '' && domain.value === autoDomain.value)

function pickDomain(value: string) {
  domain.value = value
  autoDomain.value = value
}

/** Reported before saving: a paste that will vanish into an empty file must not look successful. */
const detected = computed(() => {
  if (format.value === 'json') return t('cookies.fmtJson')
  if (format.value === 'netscape') return t('cookies.fmtNetscape')
  if (format.value === 'header') return t('cookies.fmtHeader')
  return ''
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
    editing.value = ''
  } catch (err) {
    error.value = reason(err)
  } finally {
    busy.value = false
  }
}

async function edit(target: string) {
  editing.value = target
  domain.value = target
  notice.value = ''
  error.value = ''
  try {
    raw.value = await read(target)
  } catch (err) {
    error.value = reason(err)
  }
}

/** Drops the loaded content and returns to composing a new file. */
function cancelEdit() {
  editing.value = ''
  domain.value = props.domainHint
  raw.value = ''
  error.value = ''
  notice.value = ''
  autoDomain.value = ''
  domains.value = []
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
        <li v-for="file in files" :key="file.domain" :class="{ editing: file.domain === editing }">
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
          <span class="caption">
            {{ t('cookies.domain') }}
            <em v-if="autoFilled" class="auto">{{ t('cookies.autoFilled') }}</em>
          </span>
          <input v-model="domain" spellcheck="false" placeholder="youtube.com" @input="autoDomain = ''" />
          <div v-if="domains.length > 1" class="chips">
            <button
              v-for="item in domains"
              :key="item"
              type="button"
              class="chip"
              :class="{ active: item === domain }"
              @click="pickDomain(item)"
            >
              {{ item }}
            </button>
          </div>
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
        <div class="submit">
          <button
            v-if="editing"
            class="ghost"
            type="button"
            @click="cancelEdit"
          >{{ t('cookies.cancelEdit') }}</button>
          <button class="primary" :disabled="busy || !domain.trim() || !raw.trim()" @click="submit">
            {{ t('cookies.save') }}
          </button>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.overlay {
  position: fixed; inset: 0; background: rgba(29, 27, 30, .38);
  display: flex; align-items: center; justify-content: center; padding: 24px; z-index: 20;
}
.panel {
  width: min(720px, 100%); max-height: 100%; overflow: auto;
  background: var(--panel); border: 1px solid var(--line); border-radius: 12px;
  padding: 18px; display: flex; flex-direction: column; gap: 14px;
  box-shadow: 0 18px 48px rgba(29, 27, 30, .16);
}
header { display: flex; align-items: center; justify-content: space-between; }
h2 { margin: 0; font-size: 15px; font-weight: 600; }
.dir { display: flex; align-items: center; gap: 8px; margin: 0; min-width: 0; }
.dir code {
  flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  background: var(--bg); border: 1px solid var(--line); border-radius: 6px;
  padding: 5px 8px; font-size: 12px; user-select: text;
}
.caption { color: var(--muted); font-size: 12px; display: inline-flex; align-items: center; gap: 8px; }
.list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
.list li {
  display: flex; align-items: center; justify-content: space-between; gap: 10px;
  background: var(--bg); border: 1px solid var(--line); border-radius: 8px; padding: 8px 10px;
}
.list li.editing { border-color: var(--accent); }
.name { display: flex; align-items: baseline; gap: 10px; min-width: 0; }
.name b { font-weight: 500; font-size: 13px; }
.actions { display: flex; gap: 6px; }
.empty { margin: 0; }
.form { display: flex; flex-direction: column; gap: 10px; border-top: 1px solid var(--line); padding-top: 14px; }
.field { display: flex; flex-direction: column; gap: 4px; }
input, textarea {
  background: var(--bg); color: var(--text); border: 1px solid var(--line);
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
.submit { display: flex; gap: 8px; align-self: flex-end; align-items: center; }
.primary {
  background: var(--accent); color: var(--on-accent); border: 0;
  border-radius: 8px; padding: 8px 18px; font-weight: 500;
}
.primary:disabled { opacity: .5; cursor: default; }
.muted { color: var(--muted); font-size: 12px; margin: 0; }
.auto { font-style: normal; color: var(--accent); }
.chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 4px; }
.chip {
  background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 999px; padding: 2px 10px; font-size: 12px;
}
.chip:hover { color: var(--text); border-color: var(--accent); }
.chip.active { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
.error { color: var(--bad); font-size: 12px; margin: 0; }
.ok { color: var(--ok); font-size: 12px; margin: 0; }
</style>
