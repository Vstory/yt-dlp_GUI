<script setup lang="ts">
/**
 * The one line under a row that answers "so what does this setting actually produce?".
 *
 * It is the sample video's result, not the user's: the settings page has no video of its own, and a
 * made-up name is what makes a template legible. The label says so.
 */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

const props = defineProps<{
  line: string | null
  error: string | null
  busy: boolean
  /** "Sample:" is only true of the yt-dlp runs; a value read back locally says so instead. */
  label?: string
}>()

const { t } = useI18n()
const tag = computed(() => props.label ?? t('blocks.sample'))
</script>

<template>
  <p v-if="line" class="preview" :class="{ waiting: busy }">
    <span class="tag">{{ tag }}</span>
    <code>{{ line }}</code>
  </p>
  <p v-else-if="error" class="preview bad" :title="error">
    <span class="tag">{{ t('blocks.failed') }}</span>
    <code>{{ error }}</code>
  </p>
</template>

<style scoped>
.preview {
  display: flex;
  gap: 6px;
  align-items: baseline;
  margin: 0;
  padding: 3px 8px;
  border-radius: 5px;
  background: var(--panel);
  font-size: 12px;
  line-height: 1.5;
  min-width: 0;
  transition: opacity .12s;
}

/* A run in flight keeps the last answer on screen, dimmed: blanking it would read as "no result". */
.preview.waiting {
  opacity: .55;
}

.preview.bad {
  background: transparent;
  border: 1px solid var(--bad);
}

.tag {
  flex: 0 0 auto;
  color: var(--muted);
  font-size: 11px;
}

.preview.bad .tag {
  color: var(--bad);
}

code {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text);
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  user-select: text;
}
</style>
