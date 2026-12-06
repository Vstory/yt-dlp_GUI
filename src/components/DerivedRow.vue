<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { heightDisabled, heights, sponsorCategories } from '../lib/derive'
import type { Derived } from '../lib/derive'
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
        :value="state.formatExpr"
        spellcheck="false"
        placeholder="bv*[height<=1080]+ba/b"
        :aria-label="t('config.derived.formatExpr')"
        @input="emit('update', { formatExpr: value($event) })"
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
            type="number"
            min="0"
            :value="state.retryStart"
            :aria-label="t('config.derived.retryStart')"
            @input="emit('update', { retryStart: value($event) })"
          />
          <template v-if="state.retryMode !== 'fixed'">
            <span class="dash">–</span>
            <input
              class="num"
              type="number"
              min="0"
              :value="state.retryEnd"
              :aria-label="t('config.derived.retryEnd')"
              @input="emit('update', { retryEnd: value($event) })"
            />
          </template>
          <span class="hint">{{ t('config.derived.seconds') }}</span>
        </template>
      </template>

      <template v-else-if="field === 'sleep'">
        <input
          class="num"
          type="number"
          min="0"
          :value="state.sleepMin"
          :aria-label="t('config.derived.sleepMin')"
          @input="emit('update', { sleepMin: value($event) })"
        />
        <span class="dash">–</span>
        <input
          class="num"
          type="number"
          min="0"
          :value="state.sleepMax"
          :aria-label="t('config.derived.sleepMax')"
          @input="emit('update', { sleepMax: value($event) })"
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
  grid-template-columns: 168px minmax(0, 1fr) 44px;
  align-items: start;
  gap: 2px 12px;
  padding: 4px 0;
}
/* Dashed: these are the panel's own controls, not a yt-dlp option you could type at a shell. */
.key {
  font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--muted);
  border-bottom: 1px dotted var(--line); padding: 6px 0 1px;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.control { display: flex; align-items: center; gap: 6px; min-width: 0; flex-wrap: wrap; }
/* `flex-basis: 100%` on the wrapped row: the note belongs under the control, not beside it. */
.note { flex-basis: 100%; margin: 0; font-size: 11px; line-height: 1.35; color: var(--muted); max-width: 560px; }
.control > input,
.control > select {
  flex: 1; min-width: 0; background: var(--bg); color: var(--text);
  border: 1px solid var(--line); border-radius: 6px; padding: 5px 8px;
  font: inherit; font-size: 12px; user-select: text;
}
.control > input:focus,
.control > select:focus { outline: none; border-color: var(--accent); }
.control > select { cursor: pointer; }
.control > select:disabled { opacity: .5; cursor: not-allowed; }
.num { flex: none !important; width: 64px; }
.dash { color: var(--muted); font-size: 12px; }
.hint { font-size: 11px; color: var(--muted); flex: none; }
.seg { display: inline-flex; border: 1px solid var(--line); border-radius: 6px; overflow: hidden; }
.seg button {
  background: transparent; color: var(--muted); border: 0; cursor: pointer;
  padding: 5px 10px; font: inherit; font-size: 12px;
}
.seg button + button { border-left: 1px solid var(--line); }
.seg button:hover { color: var(--text); }
.seg button.active { background: var(--accent); color: var(--on-accent); }
.tags { display: flex; flex-wrap: wrap; gap: 4px; min-width: 0; }
.tags.inert { opacity: .5; }
.tag {
  display: inline-flex; align-items: center; gap: 4px; cursor: pointer;
  border: 1px solid var(--line); border-radius: 5px; padding: 2px 6px;
  font-size: 11px; color: var(--muted);
}
.tag.on { color: var(--accent); border-color: var(--accent); }
.tag input { cursor: pointer; accent-color: var(--accent); margin: 0; }
.tag input:disabled { cursor: not-allowed; }
.badge {
  justify-self: end; align-self: start; margin-top: 6px;
  font-size: 10px; letter-spacing: .02em; color: var(--muted);
  border: 1px solid var(--line); border-radius: 4px; padding: 0 5px; line-height: 1.6;
  text-transform: uppercase;
}
.badge.on { color: var(--accent); border-color: var(--accent); }
</style>
