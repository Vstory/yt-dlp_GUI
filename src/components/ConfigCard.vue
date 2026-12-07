<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import OptionRow from './OptionRow.vue'
import DerivedRow from './DerivedRow.vue'
import { groups, isAdvanced, panel, rows } from '../lib/options'
import { groupsWithProblems, tallyOf } from '../lib/groups'
import { keyForFlag } from '../lib/invalid'
import { checkOf, parseRule } from '../lib/validate'
import { problemText } from '../lib/validateText'
import type { Group, ManagedKey, OptionValue, PanelRow, YtdlpOptions } from '../lib/options'
import type { Derived } from '../lib/derive'
import type { ConfigLayout } from '../composables/useConfig'
import type { DecodedError } from '../lib/errorCode'
import type { InvalidOption } from '../lib/invalid'
import type { Problem } from '../lib/validate'

const props = defineProps<{
  layout: ConfigLayout | null
  options: YtdlpOptions
  derived: Derived
  error: DecodedError | null
  invalid: InvalidOption[]
  /** A row the download gate asked for: the page opens its group and scrolls to it. */
  focus: string | null
}>()
const emit = defineEmits<{
  update: [key: ManagedKey, value: OptionValue | null]
  updateDerived: [patch: Partial<Derived>]
}>()

const { t } = useI18n()

const probeText = computed(() => {
  const reason = props.layout?.fallbackReason
  if (!reason) return ''
  const key =
    reason.stage === 'create-dir' ? 'createDir' : reason.stage === 'write-probe' ? 'writeProbe' : 'unknownExeDir'
  const base = t(`config.probe.${key}`, { path: reason.path })
  return reason.osError ? base + t('config.probe.osError', { code: reason.osError }) : base
})

/**
 * The file layer's refusal names a row and a rule; the sentence under the field would have said the
 * same thing, so it is reused here rather than written twice. An unknown rule falls back to naming
 * itself instead of showing an unfilled `{list}`.
 */
const errorText = computed(() => {
  const failure = props.error
  if (!failure) return ''
  if (failure.code !== 'E_OPTION_INVALID' || !failure.rule) return t(`error.${failure.code}`)
  const key = failure.flag ? keyForFlag(failure.flag) : null
  const rule = parseRule(key ? checkOf(key) : failure.rule)
  const text = problemText({
    rule: failure.rule as Problem['rule'],
    min: rule.min,
    choices: rule.choices,
  })
  const why = rule.choices?.length === 0 && failure.rule !== 'linebreak' && failure.rule !== 'quote'
    ? t('error.E_OPTION_INVALID_UNKNOWN', { rule: failure.rule })
    : t(text.key, text.params)
  return t('error.E_OPTION_INVALID', { flag: failure.flag ?? '', why })
})

function idOf(row: PanelRow): string {
  return row.kind === 'managed' ? row.key : `derived:${row.field}`
}

/**
 * One card per group, carrying its own tallies. Rows keep their declared order with the rarely used
 * ones last: the group is already the fold, so nesting a second disclosure inside it would ask the
 * user to open two things to reach one value.
 */
const grouped = computed(() =>
  groups.map((group) => {
    const tally = tallyOf(group, props.options, props.invalid)
    return {
      group,
      rows: [...panel[group]].sort((a, b) => Number(isLongTail(a)) - Number(isLongTail(b))),
      set: tally.set,
      bad: tally.bad,
    }
  }),
)

function isLongTail(row: PanelRow): boolean {
  return row.kind === 'managed' && isAdvanced(row.key)
}

/**
 * Which groups are shut. A view habit, not a setting: it lives in localStorage because anything
 * written into the conf has to be something yt-dlp can read.
 */
const COLLAPSE_KEY = 'config.collapsed'
const collapsed = ref<Set<Group>>(loadCollapsed())

function loadCollapsed(): Set<Group> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(COLLAPSE_KEY) ?? '[]')
    if (!Array.isArray(parsed)) return new Set()
    return new Set(parsed.filter((name): name is Group => groups.includes(name as Group)))
  } catch {
    return new Set()
  }
}

function persist(): void {
  localStorage.setItem(COLLAPSE_KEY, JSON.stringify([...collapsed.value]))
}

const isShut = (group: Group): boolean => collapsed.value.has(group)

function toggle(group: Group): void {
  const next = new Set(collapsed.value)
  if (next.has(group)) next.delete(group)
  else next.add(group)
  collapsed.value = next
  persist()
}

/**
 * A shut group must not be able to hide a mistake: whenever the set of refused rows changes, the
 * groups holding one open themselves. They stay open afterwards — re-closing is the user's call, not
 * something the panel keeps undoing.
 */
watch(
  () => props.invalid,
  (list) => {
    if (!list.length) return
    const next = new Set(collapsed.value)
    let opened = false
    for (const group of groupsWithProblems(list)) opened = next.delete(group) || opened
    if (opened) {
      collapsed.value = next
      persist()
    }
  },
  { immediate: true },
)

const allShut = computed(() => groups.every(isShut))

function toggleAll(): void {
  collapsed.value = allShut.value ? new Set() : new Set(groups)
  persist()
}

const root = ref<HTMLElement | null>(null)

/** Opening the group is what puts the row into the DOM, hence the wait before scrolling to it. */
async function reveal(key: string): Promise<void> {
  const group = groups.find((name) => panel[name].some((row) => idOf(row) === key))
  if (group && isShut(group)) {
    const next = new Set(collapsed.value)
    next.delete(group)
    collapsed.value = next
    persist()
  }
  await nextTick()
  root.value?.querySelector(`[data-key="${CSS.escape(key)}"]`)?.scrollIntoView({ block: 'center' })
}

/** `immediate`, because the gate may have asked for a row before this card was ever shown. */
watch(() => props.focus, (key) => { if (key) void reveal(key) }, { immediate: true })

defineExpose({ allShut, toggleAll })
</script>

<template>
  <div ref="root" class="groups">
    <p v-if="layout?.fellBack" class="warn">
      {{ t('config.fellBack', { dir: layout.dataDir }) }}
    </p>
    <p v-if="probeText" class="probe">{{ probeText }}</p>
    <p v-if="errorText" class="warn">{{ errorText }}</p>

    <!-- One card per group: the border is what makes a shut group read as one shut thing rather than
         as a heading the list happens to be missing below. -->
    <section v-for="entry in grouped" :key="entry.group" class="group">
      <button class="group-head" :aria-expanded="!isShut(entry.group)" @click="toggle(entry.group)">
        <span class="caret" :class="{ open: !isShut(entry.group) }" aria-hidden="true">▸</span>
        <span class="name">{{ t(`config.group.${entry.group}`) }}</span>
        <span v-if="entry.set" class="pill">{{ t('config.groupSet', { n: entry.set }) }}</span>
        <span v-if="entry.bad" class="pill bad">{{ t('config.groupBad', { n: entry.bad }) }}</span>
      </button>

      <div v-if="!isShut(entry.group)" class="rows">
        <template v-for="row in entry.rows" :key="idOf(row)">
          <DerivedRow
            v-if="row.kind === 'derived'"
            :field="row.field"
            :state="derived"
            @update="(patch) => emit('updateDerived', patch)"
          />
          <OptionRow
            v-else
            :option-key="row.key"
            :spec="rows[row.key]"
            :value="options[row.key]"
            @update="(value) => emit('update', row.key, value)"
          />
        </template>
      </div>
    </section>
  </div>
</template>

<style scoped>
.groups { display: flex; flex-direction: column; gap: 8px; }
.warn { margin: 0; font-size: 12px; color: var(--accent); }
.probe { margin: 0; font-size: 11px; color: var(--muted); }

.group {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  overflow: hidden;
}
/* Same height shut or open: only the caret turns and the rows below appear, so the header does not
   move under the cursor that just clicked it. */
.group-head {
  display: flex; align-items: center; gap: 8px;
  width: 100%; min-height: 44px; padding: 0 14px;
  background: transparent; border: 0; cursor: pointer;
  color: var(--text); font: inherit; text-align: left;
}
.group-head:hover .name { color: var(--accent); }
.caret {
  display: inline-block; width: 10px; flex: 0 0 auto;
  color: var(--muted); font-size: 10px;
  transition: transform .12s ease;
}
.caret.open { transform: rotate(90deg); }
.name { font-size: 14px; font-weight: 600; }
/* The tallies belong to the right edge, where they are found by a glance down the shut cards. */
.name { margin-right: auto; }
.pill {
  font-size: 11px; font-weight: 400; line-height: 1.7; padding: 0 8px; border-radius: 999px;
  color: var(--accent); border: 1px solid var(--accent);
}
.pill.bad { color: var(--on-accent); background: var(--bad); border-color: var(--bad); }
.rows { display: flex; flex-direction: column; padding: 0 14px 10px; }
</style>
