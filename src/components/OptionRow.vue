<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { isSet, suggestOf } from '../lib/options'
import { defaultOf } from '../lib/optionHelp'
import { settle } from '../lib/draft'
import { checkOf } from '../lib/validate'
import { problemText } from '../lib/validateText'
import type { Problem } from '../lib/validate'
import type { ManagedKey, OptionValue, RowSpec } from '../lib/options'

const props = defineProps<{ optionKey: ManagedKey; spec: RowSpec; value: OptionValue | undefined }>()
const emit = defineEmits<{ update: [value: OptionValue | null] }>()

const { t, te } = useI18n()

const text = computed(() => (typeof props.value === 'string' ? props.value : ''))

/**
 * The long spelling leads, matching yt-dlp's own `--help`; the single-letter key follows as a grey
 * suffix. Rows whose key is already the long one (`--proxy`) carry no suffix.
 */
const longName = computed(() => props.spec.alias ?? props.optionKey)
const shortName = computed(() => (props.spec.alias ? props.optionKey : null))

const check = computed(() => checkOf(props.optionKey))

const suggestions = computed(() => suggestOf(props.optionKey))

/**
 * One paragraph: what yt-dlp says this flag is, plus the sentence the panel needs to add (what an
 * empty box means, how the two inputs above are combined). `config.hint` only holds that second
 * half now — anything that merely repeated the help was removed.
 */
const description = computed(() => {
  const help = t(`config.desc.${props.spec.label}`)
  const extra = te(`config.hint.${props.spec.label}`) ? t(`config.hint.${props.spec.label}`) : ''
  return extra ? `${help} ${extra}` : help
})

/** yt-dlp's documented default first, the control's own example second, nothing third. */
const placeholder = computed(() => {
  if (props.spec.control?.type === 'switch' || props.spec.control?.type === 'select') return undefined
  return defaultOf(props.optionKey) ?? props.spec.control?.placeholder
})

const set = computed(() => isSet(props.value))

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

/**
 * Reset is the same move whichever control the row has: clear it, and the conf line disappears
 * rather than taking yt-dlp's default as a written value.
 */
function reset() {
  draft.value = ''
  problem.value = null
  emit('update', null)
}
</script>

<template>
  <div class="row" :data-key="optionKey" :class="{ set }">
    <div class="head">
      <code class="key">{{ longName }}</code>
      <code v-if="shortName" class="short">{{ shortName }}</code>
      <span class="badge" :class="{ on: set }">{{ set ? t('config.set') : t('config.default') }}</span>
      <button v-if="set" type="button" class="reset" @click="reset">{{ t('config.reset') }}</button>
    </div>

    <p class="desc">{{ description }}</p>

    <p v-if="message" class="error">{{ t(message.key, message.params) }}</p>

    <div class="field">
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
        :placeholder="placeholder"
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
        :placeholder="placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        :aria-invalid="problem ? 'true' : undefined"
        @input="onInput"
        @blur="commit"
        @keydown.enter.prevent="commit"
        @keydown.esc.prevent="revert"
      />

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
    </div>
  </div>
</template>

<style scoped>
/* Layout A from the design: name, then the full-width paragraph, then the value. The paragraph gets
   the whole width because it is the longest thing in the row (up to 555 characters) and halving it
   costs more height than stacking it does. */
.row {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 7px 0;
  border-top: 1px solid transparent;
}
.row.set { border-top-color: var(--line); }
.row:first-child { padding-top: 2px; }

.head {
  display: flex;
  align-items: baseline;
  gap: 7px;
  min-width: 0;
}
.key {
  font: 600 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.short {
  font: 11px/1.4 ui-monospace, Consolas, monospace; color: var(--muted);
  user-select: text;
}
/* Push the badge and reset to the right edge of the head line, whatever the name length. */
.badge { margin-left: auto; }
.badge,
.reset {
  font-size: 10px; letter-spacing: .02em; line-height: 1.6;
  border: 1px solid var(--line); border-radius: 4px; padding: 0 5px;
  color: var(--muted); background: transparent; text-transform: uppercase;
  flex: 0 0 auto;
}
.badge.on { color: var(--accent); border-color: var(--accent); }
.reset {
  cursor: pointer; text-transform: none; letter-spacing: 0;
  margin-left: -3px;
}
.reset:hover { color: var(--text); border-color: var(--accent); }

.desc {
  margin: 0; font-size: 11px; line-height: 1.45; color: var(--muted);
  user-select: text;
}

.field {
  display: flex; flex-direction: column; align-items: stretch; gap: 3px;
  min-width: 0; padding-top: 1px;
}
.field > input,
.field > select {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px;
  font: inherit; font-size: 12px; user-select: text;
}
/* Inputs carry paths and templates and want the room; a select only ever shows a short word. */
.field > input { width: 100%; max-width: 520px; }
.field > select { width: 100%; max-width: 240px; cursor: pointer; }
.field > input:focus,
.field > select:focus { outline: none; border-color: var(--accent); }
.field > input.bad { border-color: var(--bad); }
.field > input.bad:focus { border-color: var(--bad); }

/* The complaint sits between the paragraph and the box: the paragraph explains what the option
   does, the complaint explains why the value was refused. */
.error {
  margin: 0; font-size: 11px; line-height: 1.35; color: var(--bad);
  user-select: text;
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
.switch {
  display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
  align-self: flex-start; padding: 3px 0;
  font-size: 12px; color: var(--text);
}
.switch input { cursor: pointer; accent-color: var(--accent); margin: 0; }
</style>
