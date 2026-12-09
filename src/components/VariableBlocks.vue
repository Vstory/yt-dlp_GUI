<script setup lang="ts">
/**
 * The chips under a row: one drawer per group, every chip a fragment to insert at the caret.
 *
 * These are not the row's `suggest` chips. A suggestion is a whole value and replaces the box; these
 * are pieces the user assembles for themselves, which is why they insert instead of committing.
 */
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { fieldCategories, fieldsOf, snippetFor, syntaxGroups, typePrefixBlocks } from '../lib/blocks'
import type { ManagedKey } from '../lib/options'

const props = defineProps<{ optionKey: ManagedKey | 'formatExpr' }>()
const emit = defineEmits<{ insert: [snippet: string] }>()

const { t } = useI18n()

interface Drawer {
  id: string
  label: string
  blocks: { insert: string; label: string; hint?: string }[]
}

const drawers = computed<Drawer[]>(() => {
  const out: Drawer[] = []

  if (props.optionKey === '-o') {
    for (const category of fieldCategories) {
      const blocks = fieldsOf(category).map((field) => ({
        insert: snippetFor(field),
        label: snippetFor(field),
        hint: t(`blocks.categories.${category}`),
      }))
      if (blocks.length) out.push({ id: `field:${category}`, label: t(`blocks.categories.${category}`), blocks })
    }
  }

  const prefixes = typePrefixBlocks(props.optionKey as ManagedKey)
  if (prefixes.length) {
    out.push({
      id: 'prefixes',
      label: t('blocks.prefix'),
      blocks: prefixes.map((block) => ({
        insert: block.insert,
        label: block.label,
        hint: t('blocks.prefixHint'),
      })),
    })
  }

  for (const group of syntaxGroups(props.optionKey)) {
    out.push({
      id: `syntax:${group.id}`,
      label: t(`blocks.groups.${group.id}`),
      blocks: group.blocks.map((block) => ({ insert: block.insert, label: block.label })),
    })
  }

  return out
})

/** One drawer at a time: opening a second one is how the row grows taller than the page. */
const open = ref<string | null>(null)
const openDrawer = computed(() => drawers.value.find((drawer) => drawer.id === open.value) ?? null)

function toggle(id: string) {
  open.value = open.value === id ? null : id
}
</script>

<template>
  <div v-if="drawers.length" class="blocks">
    <p v-if="optionKey === '-o'" class="note">{{ t('blocks.note') }}</p>

    <!--
      The three modifiers are worth naming because none of them is discoverable from the field list,
      and one of them silently ruins the filename when used on the wrong field: `>` only formats a
      value that parses as a date, and yields NA anywhere else.
    -->
    <div v-if="optionKey === '-o'" class="mods">
      <span class="mod"><code>%(title).50s</code> {{ t('blocks.mod.truncate') }}</span>
      <span class="mod"><code>%(upload_date&gt;%Y-%m-%d)s</code> {{ t('blocks.mod.date') }}</span>
      <span class="mod"><code>%(title|{{ t('blocks.mod.fallbackWord') }})s</code> {{ t('blocks.mod.fallback') }}</span>
      <span class="mod warn">{{ t('blocks.mod.dateOnly') }}</span>
    </div>

    <div class="tabs">
      <button
        v-for="drawer in drawers"
        :key="drawer.id"
        type="button"
        class="tab"
        :class="{ on: open === drawer.id }"
        :aria-expanded="open === drawer.id"
        @mousedown.prevent
        @click="toggle(drawer.id)"
      >
        {{ drawer.label }}
      </button>
    </div>

    <div v-if="openDrawer" class="pane">
      <button
        v-for="block in openDrawer.blocks"
        :key="block.insert"
        type="button"
        class="block"
        :title="block.hint"
        @mousedown.prevent
        @click="emit('insert', block.insert)"
      >
        {{ block.label }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.blocks {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-width: 620px;
}

.note {
  margin: 0;
  font-size: 11.5px;
  line-height: 1.45;
  color: var(--muted);
}

.mods {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 10px;
  font-size: 11.5px;
  line-height: 1.6;
  color: var(--muted);
}

.mod {
  display: inline-flex;
  align-items: baseline;
  gap: 5px;
  white-space: nowrap;
}

.mod code {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 11px;
  color: var(--accent);
  user-select: text;
}

/* The one line here that is a warning rather than an example. */
.mod.warn {
  color: var(--warn);
  white-space: normal;
}

.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.tab {
  font: inherit;
  font-size: 11.5px;
  line-height: 1.7;
  color: var(--muted);
  background: transparent;
  border: 1px solid var(--line);
  border-radius: 4px;
  padding: 0 8px;
  cursor: pointer;
  transition: color .08s, border-color .08s;
}

.tab:hover {
  color: var(--text);
  border-color: var(--accent);
}

.tab.on {
  color: var(--accent);
  border-color: var(--accent);
}

.pane {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 6px;
  border: 1px dashed var(--line);
  border-radius: 6px;
  background: var(--panel);
}

.block {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 11.5px;
  line-height: 1.7;
  color: var(--accent);
  background: var(--bg);
  border: 1px solid var(--line);
  border-radius: 4px;
  padding: 0 7px;
  cursor: pointer;
  white-space: nowrap;
  transition: border-color .08s, transform .08s;
}

.block:hover {
  border-color: var(--accent);
  transform: translateY(-1px);
}
</style>
