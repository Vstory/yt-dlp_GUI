<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import AppSidebar from './components/layout/AppSidebar.vue'
import NewTaskView from './views/NewTaskView.vue'
import TasksView from './views/TasksView.vue'
import ConfigView from './views/ConfigView.vue'
import LogView from './views/LogView.vue'
import { useTools } from './composables/useTools'
import { useCookies } from './composables/useCookies'
import { useConfig } from './composables/useConfig'
import { useDownload } from './composables/useDownload'
import { counts, type TaskTab } from './lib/tasks'
import type { Page } from './lib/pages'

const { tasks } = useDownload()
const { refresh } = useTools()
const { refresh: refreshCookies } = useCookies()
const { refreshPaths: refreshConfig, invalid } = useConfig()

/** Land on the task list when there is history to look at, otherwise on the one page that can do
 *  something useful with an empty window. */
const page = ref<Page>(tasks.value.length ? 'all' : 'new')
const tabCounts = computed(() => counts(tasks.value))

function isTaskPage(p: Page): p is TaskTab {
  return p === 'all' || p === 'active' || p === 'done' || p === 'failed'
}

const showingTasks = computed(() => isTaskPage(page.value))
const taskTab = computed<TaskTab>(() => (isTaskPage(page.value) ? page.value : 'all'))

onMounted(() => {
  refresh()
  refreshCookies()
  refreshConfig()
})
</script>

<template>
  <div class="app">
    <AppSidebar :active="page" :counts="tabCounts" :invalid="invalid.length" @select="page = $event" />
    <main class="body">
      <!-- v-show, not v-if: log scroll position, folded config groups and the list's own state all
           have to survive a page switch. -->
      <NewTaskView v-show="page === 'new'" @started="page = 'all'" @fix-config="page = 'config'" />
      <TasksView v-show="showingTasks" :tab="taskTab" />
      <ConfigView v-show="page === 'config'" />
      <LogView v-show="page === 'logs'" :active="page === 'logs'" />
    </main>
  </div>
</template>

<style scoped>
.app { display: flex; height: 100%; min-height: 0; }
.body { flex: 1; min-width: 0; overflow: hidden; display: flex; flex-direction: column; }
.body > * { flex: 1; min-height: 0; }
</style>
