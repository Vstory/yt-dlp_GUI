<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import OptionPreview from './OptionPreview.vue'
import VariableBlocks from './VariableBlocks.vue'
import { implicationFor, insertAt, problemsFor } from '../lib/blocks'
import { hasPreview, useOptionPreview } from '../composables/useOptionPreview'
import { isSet, suggestOf } from '../lib/options'
import { defaultOf } from '../lib/optionHelp'
import { settle } from '../lib/draft'
import { checkOf } from '../lib/validate'
import { problemText } from '../lib/validateText'
import type { Implication, TemplateProblem } from '../lib/blocks'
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
 * Typing updates only this draft. The value reaches `useConfig` when the field is left, because a
 * half-typed rate or template would otherwise be written, flagged and rewritten on every keystroke.
 *
 * Declared before `useOptionPreview` on purpose: that composable watches its sources immediately,
 * which reads this ref during setup, so anything below it would still be in its temporal dead zone.
 */
const draft = ref(text.value)
const problem = ref<Problem | null>(null)
const message = computed(() => (problem.value ? problemText(problem.value) : null))

/**
 * A handful of rows can say what they produce without a real download. All of them are answered by
 * yt-dlp on a sample, never by a second implementation here.
 */
const previewable = computed(() => hasPreview(props.optionKey))
const previewKey = computed(() => (previewable.value ? props.optionKey : ''))
const {
  result: preview,
  busy: previewBusy,
  flush: flushPreview,
} = useOptionPreview(
  previewKey,
  computed(() => draft.value),
  previewable,
)

/**
 * Rows whose value means more than it says: `500K` is 512000 bytes to yt-dlp, and a proxy string
 * hides three parts behind one URL. Cheap enough to recompute on every keystroke.
 */
const implication = computed(() => implicationFor(props.optionKey, draft.value))
const implicationText = computed(() => (implication.value ? describe(implication.value) : null))

function describe(one: Implication): string {
  if (one.kind === 'rate') {
    const min = thousands(one.min)
    return one.max === undefined
      ? t('blocks.rate', { min })
      : t('blocks.rateRange', { min, max: thousands(one.max) })
  }
  if (one.kind === 'retries') return t('blocks.unlimited')
  return t('blocks.proxyLine', {
    scheme: one.scheme,
    where: one.port ? `${one.host}:${one.port}` : one.host,
  })
}

function thousands(value: number): string {
  return new Intl.NumberFormat('en-US').format(value)
}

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

watch(text, (next) => {
  draft.value = next
  problem.value = null
})

function onInput(event: Event) {
  draft.value = (event.target as HTMLInputElement).value
  // The old complaint is about a value that is no longer in the box.
  problem.value = null
  rememberCaret()
}

function commit() {
  const result = settle(check.value, draft.value)
  problem.value = result.problem
  // Left the box, so the preview should not keep waiting out a timer for a value that is no longer
  // being typed.
  flushPreview()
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

/**
 * Chips insert, so they need to know where the caret was. Clicking a chip blurs the input, and a
 * blurred box reports `selectionStart` 0 — remembering the position on every interaction is what
 * keeps a fragment from landing at the front of the template.
 */
const inputEl = ref<HTMLInputElement | null>(null)
const caret = ref<{ start: number; end: number } | null>(null)

function rememberCaret() {
  const input = inputEl.value
  if (input) caret.value = { start: input.selectionStart ?? 0, end: input.selectionEnd ?? 0 }
}

/**
 * A template yt-dlp accepts but misreads is worth saying out loud: `%(titel)s` silently becomes `NA`,
 * `thumnail:` silently becomes part of the filename. It does not block the value — yt-dlp takes it,
 * and refusing here would be stricter than the tool.
 */
const warnings = computed(() => problemsFor(props.optionKey, draft.value).map(warningText))

function warningText(one: TemplateProblem): string {
  if (one.kind === 'unknown-field') {
    return one.suggestion
      ? t('blocks.problem.unknownField', { token: one.token, suggestion: one.suggestion })
      : t('blocks.problem.unknownFieldNoGuess', { token: one.token })
  }
  if (one.kind === 'unknown-prefix') return t('blocks.problem.unknownPrefix', { token: one.token })
  return t('blocks.problem.missingType', { token: one.token })
}

/** Insert, not commit. `execCommand` is the only programmatic insert that keeps Ctrl+Z working. */
function insertChip(snippet: string) {
  const input = inputEl.value
  if (!input) return
  const start = caret.value?.start ?? draft.value.length
  const end = caret.value?.end ?? start
  input.focus()
  input.setSelectionRange(start, end)
  const inserted = document.execCommand('insertText', false, snippet)
  if (!inserted) {
    const next = insertAt(draft.value, start, end, snippet)
    input.value = next.text
    input.setSelectionRange(next.caret, next.caret)
  }
  draft.value = input.value
  problem.value = null
  rememberCaret()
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
  <div class="row" :data-key="optionKey">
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
        ref="inputEl"
        type="text"
        inputmode="numeric"
        :class="{ bad: problem }"
        :value="draft"
        :placeholder="placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        :aria-invalid="problem ? 'true' : undefined"
        @input="onInput"
        @click="rememberCaret"
        @keyup="rememberCaret"
        @select="rememberCaret"
        @blur="commit"
        @keydown.enter.prevent="commit"
        @keydown.esc.prevent="revert"
      />

      <input
        v-else
        ref="inputEl"
        :class="{ bad: problem }"
        :value="draft"
        spellcheck="false"
        :placeholder="placeholder"
        :aria-label="t(`config.opt.${spec.label}`)"
        :aria-invalid="problem ? 'true' : undefined"
        @input="onInput"
        @click="rememberCaret"
        @keyup="rememberCaret"
        @select="rememberCaret"
        @blur="commit"
        @keydown.enter.prevent="commit"
        @keydown.esc.prevent="revert"
      />

      <OptionPreview v-if="previewable" :line="preview?.line ?? null" :error="preview?.error ?? null" :busy="previewBusy" />
      <OptionPreview
        v-else-if="implicationText"
        :line="implicationText"
        :error="null"
        :busy="false"
        :label="t('blocks.readAs')"
      />

      <p v-for="warning in warnings" :key="warning" class="warn">{{ warning }}</p>

      <VariableBlocks v-if="spec.control?.type !== 'switch' && spec.control?.type !== 'select'" :option-key="optionKey" @insert="insertChip" />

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
  gap: 5px;
  padding: 10px 0;
}
.row:first-child { padding-top: 2px; }

.head {
  display: flex;
  align-items: baseline;
  gap: 7px;
  min-width: 0;
}
.key {
  font: 600 14px/1.45 ui-monospace, Consolas, monospace; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.short {
  font: 12px/1.45 ui-monospace, Consolas, monospace; color: var(--muted);
  user-select: text;
}
/* Push the badge and reset to the right edge of the head line, whatever the name length. */
.badge { margin-left: auto; }
.badge,
.reset {
  font-size: 11px; letter-spacing: .02em; line-height: 1.7;
  border: 1px solid var(--line); border-radius: 4px; padding: 0 7px;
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
  margin: 0; font-size: 13px; line-height: 1.5; color: var(--muted);
  user-select: text;
}

.field {
  display: flex; flex-direction: column; align-items: stretch; gap: 3px;
  min-width: 0; padding-top: 1px;
}
.field > input,
.field > select {
  background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 7px 10px;
  font: inherit; font-size: 13px; user-select: text;
}
/* Inputs carry paths and templates and want the room; a select only ever shows a short word. */
.field > input { width: 100%; max-width: 560px; }
.field > select { width: 100%; max-width: 260px; cursor: pointer; }
.field > input:focus,
.field > select:focus { outline: none; border-color: var(--accent); }
.field > input.bad { border-color: var(--bad); }
.field > input.bad:focus { border-color: var(--bad); }

/* The complaint sits between the paragraph and the box: the paragraph explains what the option
   does, the complaint explains why the value was refused. */
.error {
  margin: 0; font-size: 12px; line-height: 1.45; color: var(--bad);
  user-select: text;
}
/* Yellow, not red: yt-dlp takes this value, it just misreads it. Refusing to write it would be
   stricter than the tool itself. */
.warn {
  margin: 0; font-size: 11.5px; line-height: 1.45; color: var(--warn);
  user-select: text;
}
/* A chip row scrolls sideways instead of wrapping: a wrapping row changes the height of the panel
   under the user's cursor while they are reading it. */
.chips {
  display: flex; gap: 5px; overflow-x: auto; max-width: 560px; padding: 1px 0 2px;
  scrollbar-width: thin;
}
.chip {
  flex: 0 0 auto; cursor: pointer; white-space: nowrap;
  font: inherit; font-size: 12px; line-height: 1.7;
  color: var(--muted); background: transparent;
  border: 1px solid var(--line); border-radius: 999px; padding: 0 10px;
  transition: color .08s, border-color .08s, transform .08s, background .08s;
}
.chip:hover { color: var(--text); border-color: var(--accent); transform: translateY(-1px); }
.chip.on { color: var(--on-accent); background: var(--accent); border-color: var(--accent); }
.switch {
  display: inline-flex; align-items: center; gap: 7px; cursor: pointer;
  align-self: flex-start; padding: 3px 0;
  font-size: 13px; color: var(--text);
}
.switch input { cursor: pointer; accent-color: var(--accent); margin: 0; }
</style>
