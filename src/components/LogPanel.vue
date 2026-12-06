<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

const props = defineProps<{ lines: string[] }>()

const { t } = useI18n()
const open = ref(false)
const box = ref<HTMLElement | null>(null)
const visible = computed(() => props.lines.slice(-200))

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
    <button class="toggle" @click="open = !open">
      <span>{{ open ? '▾' : '▸' }}</span>
      {{ t('log.title') }}
      <em v-if="lines.length">({{ lines.length }})</em>
    </button>
    <pre v-if="open" ref="box" class="box">{{ lines.length ? visible.join('\n') : t('log.empty') }}</pre>
  </section>
</template>

<style scoped>
.panel { display: flex; flex-direction: column; gap: 6px; }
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
