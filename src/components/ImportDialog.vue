<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { useConfig } from '../composables/useConfig'
import type { ImportPreview } from '../composables/useConfig'
import { managedKeys, rows } from '../lib/options'
import type { OptionValue } from '../lib/options'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ close: [] }>()

const { t } = useI18n()
const { options: current, importError, previewImport, applyImport } = useConfig()

const preview = ref<ImportPreview | null>(null)
const loading = ref(false)
const copied = ref(false)

watch(
  () => props.open,
  async (open) => {
    if (!open) return
    loading.value = true
    copied.value = false
    preview.value = null
    preview.value = await previewImport()
    loading.value = false
  },
)

function show(value: OptionValue): string {
  if (value === true) return t('config.import.on')
  if (value === false) return t('config.import.off')
  return String(value)
}

/** Same long spelling the panel uses: an imported `-f` is listed as `--format`. */
function nameOf(key: string): string {
  return rows[key as keyof typeof rows]?.alias ?? key
}

/** Only the rows the imported config actually sets, in the panel's own order. */
const changes = computed(() => {
  const imported = preview.value?.options
  if (!imported) return []
  return managedKeys
    .filter((key) => imported[key] !== undefined)
    .map((key) => {
      const next = imported[key] as OptionValue
      const previous = current.value[key]
      return {
        key,
        label: `config.opt.${rows[key].label}`,
        next: show(next),
        previous: previous === undefined ? null : show(previous),
        same: previous !== undefined && JSON.stringify(previous) === JSON.stringify(next),
      }
    })
})

async function copyIgnored() {
  if (!preview.value) return
  const text = preview.value.ignored.map((entry) => `${entry.file}:${entry.line}  ${entry.text}`).join('\n')
  try {
    await writeText(text)
    copied.value = true
    setTimeout(() => (copied.value = false), 2000)
  } catch {
    copied.value = false
  }
}

function apply() {
  if (!preview.value) return
  applyImport(preview.value.options)
  emit('close')
}
</script>

<template>
  <div v-if="open" class="overlay" @click.self="emit('close')">
    <div class="dialog">
      <header>
        <h2>{{ t('config.import.title') }}</h2>
        <button class="ghost" :aria-label="t('config.import.cancel')" @click="emit('close')">✕</button>
      </header>

      <p v-if="loading" class="muted">{{ t('config.import.loading') }}</p>
      <p v-else-if="importError" class="warn">{{ t(`error.${importError}`) }}</p>

      <template v-else-if="preview">
        <p class="muted">
          {{ t('config.import.summary', { files: preview.sources.length, options: changes.length }) }}
        </p>

        <section class="block">
          <h3>{{ t('config.import.sources') }}</h3>
          <div v-for="source in preview.sources" :key="source.path" class="source">
            <span class="tag">{{ t(`config.label.${source.label}`) }}</span>
            <code class="path" :title="source.path">{{ source.path }}</code>
            <span class="enc">{{ source.encoding }}</span>
            <span class="enc">{{ t('config.import.taken', { n: source.taken }) }}</span>
          </div>
        </section>

        <section class="block">
          <h3>{{ t('config.import.changes') }}</h3>
          <p v-if="!changes.length" class="muted">{{ t('config.import.empty') }}</p>
          <div v-for="change in changes" :key="change.key" class="change">
            <code class="key">{{ nameOf(change.key) }}</code>
            <span class="value">{{ change.next }}</span>
            <span v-if="change.same" class="note">{{ t('config.import.same') }}</span>
            <span v-else-if="change.previous === null" class="note new">{{ t('config.import.new') }}</span>
            <span v-else class="note">
              {{ t('config.import.override', { old: change.previous }) }}
            </span>
          </div>
        </section>

        <section v-if="preview.ignored.length" class="block">
          <h3>{{ t('config.import.ignoredTitle', { n: preview.ignored.length }) }}</h3>
          <p class="muted">{{ t('config.import.ignoredHint') }}</p>
          <ul class="ignored">
            <li v-for="entry in preview.ignored" :key="`${entry.file}:${entry.line}:${entry.text}`">
              <code>{{ entry.text }}</code>
              <span v-if="entry.note === 'cookies'" class="note">{{ t('config.import.cookiesNote') }}</span>
            </li>
          </ul>
          <button class="ghost small" @click="copyIgnored">
            {{ copied ? t('config.import.copied') : t('config.import.copy') }}
          </button>
        </section>

        <footer>
          <button class="ghost" @click="emit('close')">{{ t('config.import.cancel') }}</button>
          <button class="primary" @click="apply">{{ t('config.import.apply') }}</button>
        </footer>
      </template>
    </div>
  </div>
</template>

<style scoped>
.overlay {
  position: fixed; inset: 0; background: rgba(0, 0, 0, .35);
  display: flex; align-items: center; justify-content: center; padding: 24px; z-index: 20;
}
.dialog {
  background: var(--panel); border: 1px solid var(--line); border-radius: 12px;
  width: min(620px, 100%); max-height: 100%; overflow: auto;
  padding: 16px 18px; display: flex; flex-direction: column; gap: 12px;
}
header { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
h2 { margin: 0; font-size: 14px; font-weight: 600; }
h3 {
  margin: 0; font-size: 11px; font-weight: 600; text-transform: uppercase;
  letter-spacing: .04em; color: var(--muted);
}
.block { display: flex; flex-direction: column; gap: 6px; }
.source, .change { display: flex; align-items: center; gap: 8px; min-width: 0; font-size: 12px; }
.tag {
  flex: none; font-size: 11px; color: var(--on-accent); background: var(--accent);
  border-radius: 4px; padding: 1px 6px;
}
.path {
  min-width: 0; flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font: 12px/1.4 ui-monospace, Consolas, monospace; user-select: text;
}
.enc {
  flex: none; font-size: 11px; color: var(--muted); border: 1px solid var(--line);
  border-radius: 4px; padding: 0 5px; line-height: 1.6;
}
.key {
  flex: none; width: 148px; font: 12px/1.4 ui-monospace, Consolas, monospace;
  color: var(--muted); user-select: text;
}
.value {
  flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  font: 12px/1.4 ui-monospace, Consolas, monospace; user-select: text;
}
.note { flex: none; font-size: 11px; color: var(--muted); }
.note.new { color: var(--accent); }
.ignored {
  margin: 0; padding-left: 16px; max-height: 160px; overflow: auto;
  font-size: 12px; color: var(--muted); display: flex; flex-direction: column; gap: 3px;
}
.ignored code { font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text); user-select: text; }
footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 12px; font-size: 12px; cursor: pointer;
}
.ghost:hover { border-color: var(--accent); }
.ghost.small { padding: 2px 8px; align-self: flex-start; }
.primary {
  background: var(--accent); color: var(--on-accent); border: 0; border-radius: 6px;
  padding: 5px 16px; font-size: 12px; cursor: pointer;
}
.muted { margin: 0; color: var(--muted); font-size: 12px; }
.warn { margin: 0; color: var(--accent); font-size: 12px; }
</style>
