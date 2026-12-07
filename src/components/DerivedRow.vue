<script setup lang="ts">
import { computed, reactive, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { heightDisabled, heights, sponsorCategories } from '../lib/derive'
import { settle } from '../lib/draft'
import { checkOf } from '../lib/validate'
import { problemText } from '../lib/validateText'
import type { Derived } from '../lib/derive'
import type { Problem } from '../lib/validate'
import type { DerivedField } from '../lib/options'

const props = defineProps<{ field: DerivedField; state: Derived }>()
const emit = defineEmits<{ update: [patch: Partial<Derived>] }>()

const { t } = useI18n()

const contentChoices = [
  { value: 'both' as const, label: 'contentBoth' },
  { value: 'audio' as const, label: 'contentAudio' },
  { value: 'video' as const, label: 'contentVideo' },
]

const retryModes = ['off', 'fixed', 'linear', 'exp'] as const
const sponsorModes = ['off', 'mark', 'remove'] as const

type DraftField = 'retryStart' | 'retryEnd' | 'sleepMin' | 'sleepMax' | 'formatExpr'

/** Same seconds rule the two conf keys carry, so a typed `-1` is refused here too. */
const SECONDS = 'num:0..inf'

/**
 * The four numeric boxes keep their own draft for the same reason `OptionRow` does: writing while
 * the user is still typing would push `retry-sleep=exp=1:` into the conf on the way to `exp=1:20`.
 */
/** Each box carries the rule its key declares, so the derived rows never invent a second opinion. */
const CHECKS: Record<DraftField, string | undefined> = {
  retryStart: SECONDS,
  retryEnd: SECONDS,
  sleepMin: SECONDS,
  sleepMax: SECONDS,
  formatExpr: checkOf('-f'),
}

const drafts = reactive<Record<DraftField, string>>({
  retryStart: props.state.retryStart,
  retryEnd: props.state.retryEnd,
  sleepMin: props.state.sleepMin,
  sleepMax: props.state.sleepMax,
  formatExpr: props.state.formatExpr,
})
const problems = reactive<Record<DraftField, Problem | null>>({
  retryStart: null,
  retryEnd: null,
  sleepMin: null,
  sleepMax: null,
  formatExpr: null,
})

// An outside change (the profile loading, a reset) wins over the draft, but never over a box the
// user is currently being told off about — that value came from them, not from the state.
watch(
  () => props.state,
  (next) => {
    if (!problems.retryStart) drafts.retryStart = next.retryStart
    if (!problems.retryEnd) drafts.retryEnd = next.retryEnd
    if (!problems.sleepMin) drafts.sleepMin = next.sleepMin
    if (!problems.sleepMax) drafts.sleepMax = next.sleepMax
    if (!problems.formatExpr) drafts.formatExpr = next.formatExpr
  },
  { deep: true },
)

const message = computed(() => {
  const first = (Object.keys(problems) as DraftField[]).find((field) => problems[field])
  return first ? problemText(problems[first] as Problem) : null
})

/** Matches `apply()`: a row is "set" when it is actually going to produce a conf line. */
const active = computed(() => {
  const s = props.state
  switch (props.field) {
    case 'content':
      return s.content !== 'both'
    case 'maxHeight':
      return s.maxHeight !== '' && !heightDisabled(s)
    case 'formatExpr':
      return s.formatExpr.trim() !== ''
    case 'retry':
      return s.retryMode !== 'off' && s.retryStart.trim() !== ''
    case 'sleep':
      return s.sleepMin.trim() !== ''
    case 'sponsor':
      return s.sponsorMode !== 'off'
    case 'categories':
      return s.sponsorMode !== 'off' && s.sponsorCategories.length > 0
  }
})

/** The height picker is dead weight once audio-only or a hand-written `-f` has taken over. */
const inertHeight = computed(() => heightDisabled(props.state))
const inertCategories = computed(() => props.state.sponsorMode === 'off')

function value(event: Event): string {
  return (event.target as HTMLInputElement | HTMLSelectElement).value
}

function onDraftInput(field: DraftField, event: Event) {
  drafts[field] = value(event)
  problems[field] = null
}

function commitDraft(field: DraftField) {
  const result = settle(CHECKS[field], drafts[field])
  problems[field] = result.problem
  if (result.problem) return
  drafts[field] = result.emit ?? ''
  emit('update', { [field]: result.emit ?? '' } as Partial<Derived>)
}

function revertDraft(field: DraftField) {
  drafts[field] = props.state[field]
  problems[field] = null
}

function toggleCategory(name: string, on: boolean) {
  const picked = props.state.sponsorCategories.filter((item) => item !== name)
  if (on) picked.push(name)
  emit('update', { sponsorCategories: picked })
}
</script>

<template>
  <div class="row">
    <code class="key" :class="{ derived: true }" :title="t('config.derived.note')">{{
      t(`config.derived.${field}`)
    }}</code>

    <div class="control">
      <div v-if="field === 'content'" class="seg">
        <button
          v-for="choice in contentChoices"
          :key="choice.value"
          type="button"
          :class="{ active: state.content === choice.value }"
          @click="emit('update', { content: choice.value })"
        >
          {{ t(`config.derived.${choice.label}`) }}
        </button>
      </div>
      <span v-if="field === 'content' && state.content === 'video'" class="hint">
        {{ t('config.derived.videoOnlyHint') }}
      </span>

      <select
        v-else-if="field === 'maxHeight'"
        :value="state.maxHeight"
        :disabled="inertHeight"
        :aria-label="t('config.derived.maxHeight')"
        @change="emit('update', { maxHeight: value($event) })"
      >
        <option value="">{{ t('config.derived.unlimited') }}</option>
        <option v-for="h in heights" :key="h" :value="h">
          {{ t('config.derived.upTo', { h }) }}
        </option>
      </select>

      <input
        v-else-if="field === 'formatExpr'"
        :class="{ bad: problems.formatExpr }"
        :value="drafts.formatExpr"
        spellcheck="false"
        placeholder="bv*[height<=1080]+ba/b"
        :aria-label="t('config.derived.formatExpr')"
        @input="onDraftInput('formatExpr', $event)"
        @blur="commitDraft('formatExpr')"
        @keydown.enter.prevent="commitDraft('formatExpr')"
        @keydown.esc.prevent="revertDraft('formatExpr')"
      />

      <template v-else-if="field === 'retry'">
        <select
          :value="state.retryMode"
          :aria-label="t('config.derived.retry')"
          @change="emit('update', { retryMode: value($event) as Derived['retryMode'] })"
        >
          <option v-for="mode in retryModes" :key="mode" :value="mode">
            {{ t(`config.derived.retry${mode[0].toUpperCase()}${mode.slice(1)}`) }}
          </option>
        </select>
        <template v-if="state.retryMode !== 'off'">
          <input
            class="num"
            :class="{ bad: problems.retryStart }"
            type="text"
            inputmode="numeric"
            :value="drafts.retryStart"
            :aria-label="t('config.derived.retryStart')"
            @input="onDraftInput('retryStart', $event)"
            @blur="commitDraft('retryStart')"
            @keydown.enter.prevent="commitDraft('retryStart')"
            @keydown.esc.prevent="revertDraft('retryStart')"
          />
          <template v-if="state.retryMode !== 'fixed'">
            <span class="dash">–</span>
            <input
              class="num"
              :class="{ bad: problems.retryEnd }"
              type="text"
              inputmode="numeric"
              :value="drafts.retryEnd"
              :aria-label="t('config.derived.retryEnd')"
              @input="onDraftInput('retryEnd', $event)"
              @blur="commitDraft('retryEnd')"
              @keydown.enter.prevent="commitDraft('retryEnd')"
              @keydown.esc.prevent="revertDraft('retryEnd')"
            />
          </template>
          <span class="hint">{{ t('config.derived.seconds') }}</span>
        </template>
      </template>

      <template v-else-if="field === 'sleep'">
        <input
          class="num"
          :class="{ bad: problems.sleepMin }"
          type="text"
          inputmode="numeric"
          :value="drafts.sleepMin"
          :aria-label="t('config.derived.sleepMin')"
          @input="onDraftInput('sleepMin', $event)"
          @blur="commitDraft('sleepMin')"
          @keydown.enter.prevent="commitDraft('sleepMin')"
          @keydown.esc.prevent="revertDraft('sleepMin')"
        />
        <span class="dash">–</span>
        <input
          class="num"
          :class="{ bad: problems.sleepMax }"
          type="text"
          inputmode="numeric"
          :value="drafts.sleepMax"
          :aria-label="t('config.derived.sleepMax')"
          @input="onDraftInput('sleepMax', $event)"
          @blur="commitDraft('sleepMax')"
          @keydown.enter.prevent="commitDraft('sleepMax')"
          @keydown.esc.prevent="revertDraft('sleepMax')"
        />
        <span class="hint">{{ t('config.derived.randomBetween') }}</span>
      </template>

      <select
        v-else-if="field === 'sponsor'"
        :value="state.sponsorMode"
        :aria-label="t('config.derived.sponsor')"
        @change="emit('update', { sponsorMode: value($event) as Derived['sponsorMode'] })"
      >
        <option v-for="mode in sponsorModes" :key="mode" :value="mode">
          {{ t(`config.derived.sponsor${mode[0].toUpperCase()}${mode.slice(1)}`) }}
        </option>
      </select>

      <div v-else class="tags" :class="{ inert: inertCategories }">
        <label
          v-for="name in sponsorCategories"
          :key="name"
          class="tag"
          :class="{ on: state.sponsorCategories.includes(name) }"
        >
          <input
            type="checkbox"
            :checked="state.sponsorCategories.includes(name)"
            :disabled="inertCategories"
            @change="toggleCategory(name, ($event.target as HTMLInputElement).checked)"
          />
          {{ name }}
        </label>
      </div>

      <p v-if="message" class="error">{{ t(message.key, message.params) }}</p>
      <p class="note">{{ t(`config.hint.${field}`) }}</p>
    </div>

    <span class="badge" :class="{ on: active }">
      {{ active ? t('config.set') : t('config.default') }}
    </span>
  </div>
</template>

<style scoped>
.row {
  display: grid;
  grid-template-columns: 176px minmax(0, 1fr) 44px;
  align-items: start;
  gap: 3px 12px;
  padding: 8px 0;
}
/* Dashed: these are the panel's own controls, not a yt-dlp option you could type at a shell. */
.key {
  font: 13px/1.45 ui-monospace, Consolas, monospace; color: var(--muted);
  border-bottom: 1px dotted var(--line); padding: 6px 0 1px;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.control { display: flex; align-items: center; gap: 6px; min-width: 0; flex-wrap: wrap; }
/* `flex-basis: 100%` on the wrapped rows: the note and the complaint belong under the control. */
.note, .error {
  flex-basis: 100%; margin: 0; font-size: 12px; line-height: 1.45; max-width: 560px;
}
.note { color: var(--muted); }
.error { color: var(--bad); }
.control > input,
.control > select {
  flex: 1; min-width: 0; background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 7px 10px;
  font: inherit; font-size: 13px; user-select: text;
}
.control > input:focus,
.control > select:focus { outline: none; border-color: var(--accent); }
.control > input.bad { border-color: var(--bad); }
.control > input.bad:focus { border-color: var(--bad); }
.control > select { cursor: pointer; }
.control > select:disabled { opacity: .5; cursor: not-allowed; }
.num { flex: none !important; width: 64px; }
.dash { color: var(--muted); font-size: 13px; }
.hint { font-size: 12px; color: var(--muted); flex: none; }
.seg { display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; }
.seg button {
  background: transparent; color: var(--muted); border: 0; cursor: pointer;
  padding: 6px 11px; font: inherit; font-size: 13px;
}
.seg button + button { border-left: 1px solid var(--line); }
.seg button:hover { color: var(--text); }
.seg button.active { background: var(--accent); color: var(--on-accent); }
.tags { display: flex; flex-wrap: wrap; gap: 4px; min-width: 0; }
.tags.inert { opacity: .5; }
.tag {
  display: inline-flex; align-items: center; gap: 4px; cursor: pointer;
  border: 1px solid var(--line); border-radius: 5px; padding: 2px 7px;
  font-size: 12px; color: var(--muted);
}
.tag.on { color: var(--accent); border-color: var(--accent); }
.tag input { cursor: pointer; accent-color: var(--accent); margin: 0; }
.tag input:disabled { cursor: not-allowed; }
.badge {
  justify-self: end; align-self: start; margin-top: 6px;
  font-size: 11px; letter-spacing: .02em; color: var(--muted);
  border: 1px solid var(--line); border-radius: 4px; padding: 0 7px; line-height: 1.7;
  text-transform: uppercase;
}
.badge.on { color: var(--accent); border-color: var(--accent); }
</style>
