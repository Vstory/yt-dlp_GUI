<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { LEVEL_NAMES } from '../../lib/logLevels'
import type { LogLevelName } from '../../lib/logLevels'
import type { LogLevel, SourceFilter } from '../../lib/logs'

const props = defineProps<{
  counts: Record<SourceFilter, number>
  source: SourceFilter
  /** Pressed level chips. Empty means no level filter, which is the opening state. */
  levels: LogLevel[]
  text: string
  dates: string[]
  /** `''` is today. */
  date: string
  guiLevel: LogLevelName
  ytdlpLevel: LogLevelName
  autoScroll: boolean
}>()

const emit = defineEmits<{
  source: [value: SourceFilter]
  levels: [value: LogLevel[]]
  text: [value: string]
  date: [value: string]
  guiLevel: [value: LogLevelName]
  ytdlpLevel: [value: LogLevelName]
  autoScroll: [value: boolean]
}>()

const { t } = useI18n()

const SOURCES: SourceFilter[] = ['all', 'gui', 'ytdlp']

function toggleLevel(level: LogLevel): void {
  emit('levels', props.levels.includes(level) ? props.levels.filter((one) => one !== level) : [...props.levels, level])
}

function onText(event: Event): void {
  emit('text', (event.target as HTMLInputElement).value)
}

function onDate(event: Event): void {
  emit('date', (event.target as HTMLSelectElement).value)
}

function onGuiLevel(event: Event): void {
  emit('guiLevel', (event.target as HTMLSelectElement).value as LogLevelName)
}

function onYtdlpLevel(event: Event): void {
  emit('ytdlpLevel', (event.target as HTMLSelectElement).value as LogLevelName)
}
</script>

<template>
  <div class="toolbar">
    <!-- Source is a filter, not a page: both files are always read, the segments decide what shows. -->
    <div class="segments" role="tablist">
      <button
        v-for="one in SOURCES"
        :key="one"
        type="button"
        role="tab"
        class="segment"
        :class="{ on: source === one }"
        :aria-selected="source === one"
        @click="emit('source', one)"
      >
        {{ t(`log.source.${one}`) }}
        <span class="count">{{ counts[one] }}</span>
      </button>
    </div>

    <label class="pick" :title="t('log.guiLevelHint')">
      <span>{{ t('log.guiLevel') }}</span>
      <select :value="guiLevel" @change="onGuiLevel">
        <option v-for="level in LEVEL_NAMES" :key="level" :value="level">
          {{ t(`log.level.${level}`) }}
        </option>
      </select>
    </label>

    <label class="pick" :title="t('log.ytdlpLevelHint')">
      <span>{{ t('log.ytdlpLevel') }}</span>
      <select :value="ytdlpLevel" @change="onYtdlpLevel">
        <option v-for="level in LEVEL_NAMES" :key="level" :value="level">
          {{ t(`log.level.${level}`) }}
        </option>
      </select>
    </label>

    <div class="filters">
      <button
        v-for="level in LEVEL_NAMES"
        :key="level"
        type="button"
        class="chip"
        :class="[{ on: levels.includes(level) }, level]"
        @click="toggleLevel(level)"
      >
        {{ t(`log.level.${level}`) }}
      </button>

      <input
        class="search"
        type="search"
        spellcheck="false"
        :value="text"
        :placeholder="t('log.filter')"
        :aria-label="t('log.filter')"
        @input="onText"
      />

      <select class="date" :value="date" :aria-label="t('log.date')" @change="onDate">
        <option value="">{{ t('log.today') }}</option>
        <option v-for="day in dates" :key="day" :value="day">{{ day }}</option>
      </select>

      <label class="auto">
        <input
          type="checkbox"
          :checked="autoScroll"
          @change="emit('autoScroll', ($event.target as HTMLInputElement).checked)"
        />
        <span>{{ t('log.autoScroll') }}</span>
      </label>
    </div>
  </div>
</template>

<style scoped>
.toolbar { display: flex; flex-direction: column; gap: 8px; }
.segments { display: flex; gap: 2px; align-self: flex-start; background: var(--bg); border: 1px solid var(--line); border-radius: 7px; padding: 2px; }
.segment {
  display: inline-flex; align-items: center; gap: 5px;
  background: transparent; border: 0; border-radius: 5px; padding: 3px 9px;
  color: var(--muted); font: inherit; font-size: 12px; cursor: pointer;
}
.segment:hover { color: var(--text); }
.segment.on { background: var(--panel); color: var(--text); }
.count { font-size: 10px; color: var(--muted); }
.segment.on .count { color: var(--accent); }
.pick { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; color: var(--muted); }
.pick select,
.date,
.search {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 3px 6px;
  font: inherit; font-size: 12px; cursor: pointer;
}
.filters { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
.chip {
  background: transparent; border: 1px solid var(--line); border-radius: 999px;
  padding: 0 10px; font: inherit; font-size: 12px; line-height: 1.8;
  color: var(--muted); cursor: pointer;
}
.chip:hover { color: var(--text); border-color: var(--accent); }
.chip.on { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
.chip.on.error { background: var(--bad); border-color: var(--bad); }
.search { flex: 1 1 160px; min-width: 120px; cursor: text; max-width: 320px; user-select: text; }
.auto { display: inline-flex; align-items: center; gap: 5px; font-size: 12px; color: var(--muted); cursor: pointer; }
.auto input { accent-color: var(--accent); margin: 0; cursor: pointer; }
</style>
