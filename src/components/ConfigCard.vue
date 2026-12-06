<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import OptionRow from './OptionRow.vue'
import DerivedRow from './DerivedRow.vue'
import { groups, panel, rows } from '../lib/options'
import type { Group, ManagedKey, OptionValue, PanelRow, YtdlpOptions } from '../lib/options'
import type { Derived } from '../lib/derive'
import type { ConfigLayout, WriteState } from '../composables/useConfig'

const props = defineProps<{
  layout: ConfigLayout | null
  options: YtdlpOptions
  derived: Derived
  state: WriteState
  errorCode: string | null
}>()
const emit = defineEmits<{
  update: [key: ManagedKey, value: OptionValue | null]
  updateDerived: [patch: Partial<Derived>]
  import: []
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

const stateText = computed(() => {
  if (!props.layout) return ''
  switch (props.state) {
    case 'pending':
    case 'saving':
      return t('config.state.saving')
    case 'saved':
      return t('config.state.saved')
    case 'failed':
      return t('config.state.failed')
    default:
      return ''
  }
})

type ManagedRow = Extract<PanelRow, { kind: 'managed' }>

/** Only a managed row can sit behind the disclosure; derived rows are always worth seeing. */
const isFolded = (row: PanelRow): row is ManagedRow =>
  row.kind === 'managed' && rows[row.key].advanced === true

const grouped = computed(() =>
  groups.map((group) => ({
    group,
    common: panel[group].filter((row): boolean => !isFolded(row)),
    advanced: panel[group].filter((row): row is ManagedRow => isFolded(row)),
  })),
)

function idOf(row: PanelRow): string {
  return row.kind === 'managed' ? row.key : `derived:${row.field}`
}

/** Which disclosures the user opened; a UI habit, so it lives beside the panel rather than in the conf. */
const OPEN_KEY = 'configAdvancedGroups'
const open = ref<Set<Group>>(loadOpen())

function loadOpen(): Set<Group> {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(OPEN_KEY) ?? '[]')
    if (!Array.isArray(parsed)) return new Set()
    return new Set(parsed.filter((name): name is Group => groups.includes(name as Group)))
  } catch {
    return new Set()
  }
}

function toggle(group: Group) {
  const next = new Set(open.value)
  if (next.has(group)) next.delete(group)
  else next.add(group)
  open.value = next
  localStorage.setItem(OPEN_KEY, JSON.stringify([...next]))
}
</script>

<template>
  <section class="card">
    <header class="head">
      <div class="title">
        <h2>{{ t('config.title') }}</h2>
        <span v-if="stateText" class="state" :class="state">{{ stateText }}</span>
      </div>
      <button class="ghost small" @click="emit('import')">{{ t('config.import.open') }}</button>
    </header>

    <p v-if="layout" class="conf" :title="layout.confPath">
      {{ t('config.conf') }}<code>{{ layout.confPath }}</code>
    </p>
    <p v-if="layout?.fellBack" class="warn">
      {{ t('config.fellBack', { dir: layout.dataDir }) }}
    </p>
    <p v-if="probeText" class="probe">{{ probeText }}</p>
    <p v-if="errorCode" class="warn">{{ t(`error.${errorCode}`) }}</p>

    <div v-for="entry in grouped" :key="entry.group" class="group">
      <h3>{{ t(`config.group.${entry.group}`) }}</h3>
      <template v-for="row in entry.common" :key="idOf(row)">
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
      <template v-if="entry.advanced.length">
        <button class="disclosure" @click="toggle(entry.group)">
          <span class="caret" :class="{ open: open.has(entry.group) }">▸</span>
          {{ t('config.advanced', { n: entry.advanced.length }) }}
        </button>
        <template v-if="open.has(entry.group)">
          <OptionRow
            v-for="row in entry.advanced"
            :key="row.key"
            :option-key="row.key"
            :spec="rows[row.key]"
            :value="options[row.key]"
            @update="(value) => emit('update', row.key, value)"
          />
        </template>
      </template>
    </div>
  </section>
</template>

<style scoped>
.card {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 14px 16px; display: flex; flex-direction: column; gap: 10px;
}
.head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.title { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
h2 { margin: 0; font-size: 13px; font-weight: 600; }
/* A section head, not a row label: the groups are the only navigation this panel has. */
h3 {
  margin: 0; font-size: 12px; font-weight: 700; text-transform: uppercase;
  letter-spacing: .05em; color: var(--text);
}
.group { display: flex; flex-direction: column; gap: 6px; }
.group + .group { margin-top: 8px; padding-top: 12px; border-top: 1px solid var(--line); }
.state { font-size: 11px; color: var(--muted); }
.state.failed { color: var(--bad); }
.conf {
  margin: 0; font-size: 12px; color: var(--muted); display: flex; gap: 6px;
  min-width: 0; overflow: hidden;
}
.conf code {
  font: 12px/1.4 ui-monospace, Consolas, monospace; color: var(--text);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text;
}
.warn { margin: 0; font-size: 12px; color: var(--accent); }
.probe { margin: 2px 0 0; font-size: 11px; color: var(--muted); }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 2px 8px; font-size: 12px; cursor: pointer;
}
.ghost:hover { border-color: var(--accent); }
.disclosure {
  display: flex; align-items: center; gap: 6px; align-self: flex-start;
  background: transparent; border: 0; padding: 2px 0; cursor: pointer;
  color: var(--muted); font: inherit; font-size: 11px;
}
.disclosure:hover { color: var(--text); }
.caret { display: inline-block; transition: transform .12s ease; }
.caret.open { transform: rotate(90deg); }
</style>
