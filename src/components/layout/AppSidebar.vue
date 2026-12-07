<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { getVersion } from '@tauri-apps/api/app'
import NavIcon from './NavIcon.vue'
import { useTools } from '../../composables/useTools'
import { useTheme } from '../../composables/useTheme'
import type { ThemeChoice } from '../../composables/useTheme'
import type { TaskTab } from '../../lib/tasks'
import type { Page } from '../../lib/pages'

defineProps<{ active: Page; counts: Record<TaskTab, number>; invalid: number }>()
const emit = defineEmits<{ select: [Page] }>()

const { t, locale } = useI18n()
const { choice: themeChoice, set: setTheme } = useTheme()
const { status, checking, refresh } = useTools()

/** Read from `tauri.conf.json` at runtime, not from package.json: one source, no drift. */
const version = ref('')
onMounted(async () => {
  try {
    version.value = await getVersion()
  } catch {
    version.value = ''
  }
})

const taskTabs: { key: TaskTab; label: string; icon: 'list' | 'play' | 'check' | 'alert' }[] = [
  { key: 'all', label: 'nav.all', icon: 'list' },
  { key: 'active', label: 'nav.active', icon: 'play' },
  { key: 'done', label: 'nav.done', icon: 'check' },
  { key: 'failed', label: 'nav.failed', icon: 'alert' },
]

function toggleLocale() {
  const next = locale.value === 'en' ? 'zh-CN' : 'en'
  locale.value = next
  localStorage.setItem('locale', next)
}

function dotClass(found: boolean | undefined): string {
  if (found === undefined) return ''
  return found ? 'ok' : 'bad'
}
</script>

<template>
  <aside class="side">
    <div class="brand">
      <span class="name">{{ t('app.title') }}</span>
      <span v-if="version" class="ver">v{{ version }}</span>
    </div>

    <button class="primary" :class="{ on: active === 'new' }" @click="emit('select', 'new')">
      <NavIcon name="plus" />
      <span class="label">{{ t('nav.new') }}</span>
    </button>

    <p class="group">{{ t('nav.tasks') }}</p>
    <nav class="items">
      <button
        v-for="tab in taskTabs"
        :key="tab.key"
        class="item"
        :class="{ on: active === tab.key }"
        @click="emit('select', tab.key)"
      >
        <NavIcon :name="tab.icon" />
        <span class="label">{{ t(tab.label) }}</span>
        <span class="count">{{ counts[tab.key] }}</span>
      </button>
    </nav>

    <div class="divider" />

    <nav class="items">
      <button
        class="item"
        :class="{ on: active === 'config' }"
        :title="invalid ? t('config.invalid.badge', { n: invalid }) : undefined"
        @click="emit('select', 'config')"
      >
        <NavIcon name="gear" />
        <span class="label">{{ t('nav.config') }}</span>
        <span v-if="invalid" class="count bad">{{ invalid }}</span>
      </button>
      <button class="item" :class="{ on: active === 'logs' }" @click="emit('select', 'logs')">
        <NavIcon name="doc" />
        <span class="label">{{ t('nav.logs') }}</span>
      </button>
    </nav>

    <div class="foot">
      <div class="prefs">
        <select
          class="theme"
          :value="themeChoice"
          :title="t('theme.label')"
          :aria-label="t('theme.label')"
          @change="setTheme(($event.target as HTMLSelectElement).value as ThemeChoice)"
        >
          <option value="system">{{ t('theme.system') }}</option>
          <option value="light">{{ t('theme.light') }}</option>
          <option value="dark">{{ t('theme.dark') }}</option>
        </select>
        <button class="ghost" :title="t('nav.locale')" @click="toggleLocale">
          {{ locale === 'en' ? '中文' : 'EN' }}
        </button>
      </div>
      <button class="tools" :title="t('tools.label')" @click="refresh">
        <span class="dot" :class="dotClass(status?.ytdlp.found)" />
        <span class="dot" :class="dotClass(status?.ffmpeg.found)" />
        <span class="toolLabel">{{ checking ? t('tools.checking') : t('tools.label') }}</span>
      </button>
    </div>
  </aside>
</template>

<style scoped>
/* Sidebar is 208px, or an icon rail when the window cannot afford it (see the media query). */
.side {
  width: 208px; flex: none; display: flex; flex-direction: column; gap: 4px;
  padding: 14px 12px 12px; border-right: 1px solid var(--line); background: var(--panel);
}
.brand { display: flex; flex-direction: column; gap: 4px; padding: 2px 4px 10px; }
.name { font-size: 15px; font-weight: 600; }
.ver {
  align-self: flex-start; font-size: 11px; color: var(--muted);
  background: var(--bg); border-radius: 5px; padding: 1px 6px; font-variant-numeric: tabular-nums;
}
.primary {
  display: flex; align-items: center; gap: 8px; width: 100%;
  background: var(--accent); color: var(--on-accent); border: 1px solid var(--accent);
  border-radius: 8px; padding: 8px 12px; font: inherit; font-size: 13px; font-weight: 600; cursor: pointer;
}
.primary:hover { filter: brightness(1.08); }
.group { margin: 12px 0 2px; padding: 0 6px; font-size: 11px; color: var(--muted); }
.items { display: flex; flex-direction: column; gap: 2px; }
.item {
  display: flex; align-items: center; gap: 8px; width: 100%;
  background: transparent; color: var(--muted); border: 1px solid transparent;
  border-radius: 7px; padding: 6px 8px; font: inherit; font-size: 13px; cursor: pointer; text-align: left;
}
.item:hover { color: var(--text); }
/* Selected state is a raised surface, not a tint: the sidebar itself is already tinted. */
.item.on { background: var(--bg); border-color: var(--line); color: var(--text); }
.label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.count {
  font-size: 11px; color: var(--muted); background: var(--bg); border-radius: 9px;
  padding: 0 6px; min-width: 20px; text-align: center; font-variant-numeric: tabular-nums;
}
.item.on .count { background: var(--panel); }
/* The one place red appears in the shell: rows the rules would refuse, which block a download. */
.count.bad { color: var(--on-accent); background: var(--bad); }
.item.on .count.bad { background: var(--bad); }
.divider { height: 1px; background: var(--line); margin: 10px 4px; }
.foot { margin-top: auto; display: flex; flex-direction: column; gap: 8px; padding-top: 12px; border-top: 1px solid var(--line); }
.prefs { display: flex; gap: 6px; }
.theme {
  flex: 1; background: var(--bg); color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 6px; font: inherit; font-size: 12px; cursor: pointer;
}
.theme:hover { border-color: var(--accent); }
.ghost {
  background: var(--bg); color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 8px; font: inherit; font-size: 12px; cursor: pointer;
}
.ghost:hover { border-color: var(--accent); }
.tools {
  display: flex; align-items: center; gap: 6px; background: transparent; border: 0;
  color: var(--muted); font: inherit; font-size: 11px; padding: 0 4px; cursor: pointer;
}
.dot { width: 6px; height: 6px; border-radius: 50%; background: var(--line); }
.dot.ok { background: var(--ok); }
.dot.bad { background: var(--bad); }
.toolLabel { margin-left: auto; }

/* Icon rail: below this width the labels cost more than the list gains. */
@media (max-width: 720px) {
  .side { width: 48px; padding: 12px 6px; align-items: center; }
  .brand .name, .group, .label, .ver, .toolLabel, .theme { display: none; }
  .primary { justify-content: center; padding: 8px; }
  .item { justify-content: center; padding: 7px 4px; position: relative; }
  .count {
    position: absolute; top: 1px; right: 2px; min-width: 0; padding: 0 3px;
    font-size: 9px; line-height: 1.4;
  }
  .prefs { flex-direction: column; width: 100%; }
  .foot { width: 100%; align-items: center; }
  .tools { gap: 3px; }
}
</style>
