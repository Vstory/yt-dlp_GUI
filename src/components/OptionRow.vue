<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { formatPresets, isSet } from '../lib/options'
import type { ManagedKey, OptionValue, RowSpec } from '../lib/options'

const props = defineProps<{ optionKey: ManagedKey; spec: RowSpec; value: OptionValue | undefined }>()
const emit = defineEmits<{ update: [value: OptionValue | null] }>()

const { t } = useI18n()

const text = computed(() => (typeof props.value === 'string' ? props.value : ''))

function onText(event: Event) {
  const next = (event.target as HTMLInputElement).value
  emit('update', next === '' ? null : next)
}

/** Ticking writes the flag; unticking clears the row, so the file goes back to "not set". */
function onSwitch(event: Event) {
  emit('update', (event.target as HTMLInputElement).checked ? true : null)
}

function onSelect(event: Event) {
  const next = (event.target as HTMLSelectElement).value
  emit('update', next === '' ? null : next)
}
</script>

<template>
  <div class="row">
    <code class="key">{{ optionKey }}</code>

    <div class="control">
      <label v-if="spec.control.type === 'switch'" class="switch">
        <input type="checkbox" :checked="value === true" @change="onSwitch" />
        <span>{{ t(`config.opt.${spec.label}`) }}</span>
      </label>

      <select
        v-else-if="spec.control.type === 'select'"
        :value="text"
        :aria-label="t(`config.opt.${spec.label}`)"
        @change="onSelect"
      >
        <option value="">{{ t('config.notSet') }}</option>
        <option v-for="choice in spec.control.choices" :key="choice" :value="choice">
          {{ choice }}
        </option>
      </select>

      <input
        v-else-if="spec.control.type === 'number'"
        type="number"
        min="1"
        :value="text"
        :placeholder="spec.control.placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        @input="onText"
      />

      <div v-else-if="spec.control.type === 'format'" class="formatRow">
        <input
          :value="text"
          spellcheck="false"
          :placeholder="t('config.opt.format')"
          :aria-label="t('config.opt.format')"
          @input="onText"
        />
        <button
          v-for="preset in formatPresets"
          :key="preset.label"
          class="chip"
          :class="{ active: text === (preset.value ?? '') }"
          @click="emit('update', preset.value)"
        >
          {{ t(`config.preset.${preset.label}`) }}
        </button>
      </div>

      <input
        v-else
        :value="text"
        spellcheck="false"
        :placeholder="spec.control.placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        @input="onText"
      />
    </div>

    <span class="badge" :class="{ on: isSet(value) }">
      {{ isSet(value) ? t('config.set') : t('config.default') }}
    </span>
  </div>
</template>

<style scoped>
.row { display: grid; grid-template-columns: 148px 1fr auto; align-items: center; gap: 10px; }
.key {
  font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--muted);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.control { display: flex; align-items: center; gap: 6px; min-width: 0; }
.control > input,
.control > select {
  flex: 1; min-width: 0; background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px;
  font: inherit; font-size: 12px; user-select: text;
}
.control > input:focus,
.control > select:focus { outline: none; border-color: var(--accent); }
.control > select { cursor: pointer; }
.switch {
  display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
  font-size: 12px; color: var(--text);
}
.switch input { cursor: pointer; accent-color: var(--accent); }
.formatRow { display: flex; align-items: center; gap: 6px; min-width: 0; flex: 1; }
.formatRow input {
  flex: 1; min-width: 0; background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px;
  font: inherit; font-size: 12px; user-select: text;
}
.formatRow input:focus { outline: none; border-color: var(--accent); }
.chip {
  flex: none; background: transparent; color: var(--muted); border: 1px solid var(--line);
  border-radius: 5px; padding: 3px 7px; font: inherit; font-size: 11px; cursor: pointer;
}
.chip:hover { color: var(--text); border-color: var(--accent); }
.chip.active { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
.badge {
  flex: none; font-size: 10px; letter-spacing: .02em; color: var(--muted);
  border: 1px solid var(--line); border-radius: 4px; padding: 0 5px; line-height: 1.6;
  text-transform: uppercase;
}
.badge.on { color: var(--accent); border-color: var(--accent); }
</style>
