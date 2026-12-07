<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { isSet, suggestOf } from '../lib/options'
import { settle } from '../lib/draft'
import { checkOf } from '../lib/validate'
import { problemText } from '../lib/validateText'
import type { Problem } from '../lib/validate'
import type { ManagedKey, OptionValue, RowSpec } from '../lib/options'

const props = defineProps<{ optionKey: ManagedKey; spec: RowSpec; value: OptionValue | undefined }>()
const emit = defineEmits<{ update: [value: OptionValue | null] }>()

const { t } = useI18n()

const text = computed(() => (typeof props.value === 'string' ? props.value : ''))

/**
 * The long spelling is what the panel shows, matching yt-dlp's own `--help`. The single-letter
 * keys (`-N`, `-r`, `-R`, `-f`, `-o`, `-P`, `-S`, `-k`, `-x`) are internal keys only.
 */
const displayName = computed(() => props.spec.alias ?? props.optionKey)

const check = computed(() => checkOf(props.optionKey))

const suggestions = computed(() => suggestOf(props.optionKey))

/**
 * Typing updates only this draft. The value reaches `useConfig` when the field is left, because a
 * half-typed rate or template would otherwise be written, flagged and rewritten on every keystroke.
 */
const draft = ref(text.value)
const problem = ref<Problem | null>(null)
const message = computed(() => (problem.value ? problemText(problem.value) : null))

watch(text, (next) => {
  draft.value = next
  problem.value = null
})

function onInput(event: Event) {
  draft.value = (event.target as HTMLInputElement).value
  // The old complaint is about a value that is no longer in the box.
  problem.value = null
}

function commit() {
  const result = settle(check.value, draft.value)
  problem.value = result.problem
  if (result.problem) return
  draft.value = result.emit ?? ''
  emit('update', result.emit)
}

/**
 * A chip is a whole value, not text to be edited in: it commits at once. Clicking the one already in
 * force clears the row instead, which is the only way back to "yt-dlp default" from a chip.
 *
 * The click is taken on `mousedown` too, because leaving the field first would commit whatever
 * half-typed draft is in the box.
 */
function applyChip(choice: string) {
  problem.value = null
  if (text.value === choice) {
    draft.value = ''
    emit('update', null)
    return
  }
  draft.value = choice
  emit('update', choice)
}

/** Esc abandons the draft: the row goes back to what the conf actually says. */
function revert() {
  draft.value = text.value
  problem.value = null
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
  <div class="row" :data-key="optionKey">
    <code class="key">{{ displayName }}</code>

    <div class="control">
      <label v-if="spec.control?.type === 'switch'" class="switch">
        <input type="checkbox" :checked="value === true" @change="onSwitch" />
        <span>{{ t(`config.opt.${spec.label}`) }}</span>
      </label>

      <select
        v-else-if="spec.control?.type === 'select'"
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
        v-else-if="spec.control?.type === 'number'"
        type="text"
        inputmode="numeric"
        :class="{ bad: problem }"
        :value="draft"
        :placeholder="spec.control.placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        :aria-invalid="problem ? 'true' : undefined"
        @input="onInput"
        @blur="commit"
        @keydown.enter.prevent="commit"
        @keydown.esc.prevent="revert"
      />

      <input
        v-else
        :class="{ bad: problem }"
        :value="draft"
        spellcheck="false"
        :placeholder="spec.control?.type === 'text' ? spec.control.placeholder : undefined"
        :aria-label="t(`config.opt.${spec.label}`)"
        :aria-invalid="problem ? 'true' : undefined"
        @input="onInput"
        @blur="commit"
        @keydown.enter.prevent="commit"
        @keydown.esc.prevent="revert"
      />

      <p v-if="message" class="error">{{ t(message.key, message.params) }}</p>
      <div v-if="suggestions.length" class="chips">
        <button
          v-for="choice in suggestions"
          :key="choice"
          type="button"
          class="chip"
          :class="{ on: choice === text }"
          @mousedown.prevent
          @click="applyChip(choice)"
        >
          {{ choice }}
        </button>
      </div>
      <p class="note">{{ t(`config.hint.${spec.label}`) }}</p>
    </div>

    <span class="badge" :class="{ on: isSet(value) }">
      {{ isSet(value) ? t('config.set') : t('config.default') }}
    </span>
  </div>
</template>

<style scoped>
/* Three columns: flag, control, state. `start` rather than `center`, because a row is up to three
   lines tall now (control + note) and centring pushed the flag away from its own value. */
.row {
  display: grid;
  grid-template-columns: 196px minmax(0, 1fr) 44px;
  align-items: start;
  gap: 2px 12px;
  padding: 4px 0;
}
/* One rule only. Two `.control` blocks used to exist here and the second one set
   `align-items: center`, which shrank every control to its content width and centred it — the wide
   empty gutter in the middle column was that. */
.control {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 2px;
  min-width: 0;
}
.control > input,
.control > select {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px;
  font: inherit; font-size: 12px; user-select: text;
}
/* Inputs carry paths and templates and want the room; a select only ever shows a short word. */
.control > input { width: 100%; max-width: 520px; }
.control > select { width: 100%; max-width: 240px; cursor: pointer; }
.control > input:focus,
.control > select:focus { outline: none; border-color: var(--accent); }
.control > input.bad { border-color: var(--bad); }
.control > input.bad:focus { border-color: var(--bad); }
/* The complaint sits above the hint: the hint explains what the option does, the error explains
   why the value in the box was refused. */
.error {
  margin: 0; font-size: 11px; line-height: 1.35; color: var(--bad);
  max-width: 560px; user-select: text;
}
/* A chip row scrolls sideways instead of wrapping: a wrapping row changes the height of the panel
   under the user's cursor while they are reading it. */
.chips {
  display: flex; gap: 4px; overflow-x: auto; max-width: 520px; padding: 1px 0 2px;
  scrollbar-width: thin;
}
.chip {
  flex: 0 0 auto; cursor: pointer; white-space: nowrap;
  font: inherit; font-size: 11px; line-height: 1.6;
  color: var(--muted); background: transparent;
  border: 1px solid var(--line); border-radius: 999px; padding: 0 8px;
  transition: color .08s, border-color .08s, transform .08s, background .08s;
}
.chip:hover { color: var(--text); border-color: var(--accent); transform: translateY(-1px); }
.chip.on { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
/* One sentence per row: the flag name alone does not say what most of them do. */
.note {
  margin: 0; font-size: 11px; line-height: 1.35; color: var(--muted);
  max-width: 560px; user-select: text;
}
.key {
  font: 600 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text);
  padding-top: 6px;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.switch {
  display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
  align-self: flex-start; padding: 3px 0;
  font-size: 12px; color: var(--text);
}
.switch input { cursor: pointer; accent-color: var(--accent); margin: 0; }
.badge {
  justify-self: end; align-self: start; margin-top: 6px;
  font-size: 10px; letter-spacing: .02em; color: var(--muted);
  border: 1px solid var(--line); border-radius: 4px; padding: 0 5px; line-height: 1.6;
  text-transform: uppercase;
}
.badge.on { color: var(--accent); border-color: var(--accent); }
</style>
