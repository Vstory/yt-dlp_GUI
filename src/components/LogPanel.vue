<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'

const props = defineProps<{ lines: string[]; debug: boolean }>()
const emit = defineEmits(['toggle-debug', 'open-logs', 'open-downloads'])

const { t } = useI18n()
const open = ref(false)
const box = ref<HTMLElement | null>(null)
const visible = computed(() => props.lines.slice(-200))
const copied = ref(false)
const failed = ref(false)

/** Copies the whole buffer, not just the 200 lines on screen. */
async function copy() {
  try {
    await writeText(props.lines.join('\n'))
    copied.value = true
  } catch {
    // A missing `clipboard-manager:allow-write-text` used to fail silently here, which made the
    // button look dead. Say so instead.
    failed.value = true
  }
  setTimeout(() => {
    copied.value = false
    failed.value = false
  }, 1500)
}

watch(
  () => props.lines.length,
  async () => {
    if (!open.value) return
    await nextTick()
    if (box.value) box.value.scrollTop = box.value.scrollHeight
  },
)
</script>

<template>
  <section class="panel">
    <div class="head">
      <button class="toggle" @click="open = !open">
        <span>{{ open ? '▾' : '▸' }}</span>
        {{ t('log.title') }}
        <em v-if="lines.length">({{ lines.length }})</em>
      </button>
      <div class="actions">
        <label class="debug" :title="t('log.debugHint')">
          <input type="checkbox" :checked="debug" @change="emit('toggle-debug')" />
          {{ t('log.debug') }}
        </label>
        <button class="copy" @click="emit('open-downloads')">{{ t('log.downloads') }}</button>
        <button class="copy" @click="emit('open-logs')">{{ t('log.folder') }}</button>
        <button v-if="lines.length" class="copy" @click="copy">
          {{ failed ? t('log.copyFail') : copied ? t('log.copied') : t('log.copy') }}
        </button>
      </div>
    </div>
    <pre v-if="open" ref="box" class="box">{{ lines.length ? visible.join('\n') : t('log.empty') }}</pre>
  </section>
</template>

<style scoped>
.panel { display: flex; flex-direction: column; gap: 6px; }
.head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.actions { display: flex; align-items: center; gap: 8px; }
.debug {
  display: inline-flex; align-items: center; gap: 4px;
  color: var(--muted); font-size: 12px; cursor: pointer; user-select: none;
}
.debug:hover { color: var(--text); }
.debug input { margin: 0; accent-color: var(--accent); }
.copy {
  background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font-size: 12px; cursor: pointer;
}
.copy:hover { color: var(--text); border-color: var(--accent); }
.toggle {
  align-self: flex-start; display: inline-flex; align-items: center; gap: 6px;
  background: transparent; border: 0; color: var(--muted); font: inherit; font-size: 12px;
  cursor: pointer; padding: 0;
}
.toggle:hover { color: var(--text); }
.toggle em { font-style: normal; opacity: .7; }
.box {
  margin: 0; max-height: 200px; overflow: auto; background: var(--panel);
  border: 1px solid var(--line); border-radius: 8px; padding: 10px;
  font: 12px/1.5 ui-monospace, Consolas, monospace; white-space: pre-wrap; word-break: break-all;
  user-select: text;
}
</style>
