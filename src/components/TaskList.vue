<script setup lang="ts">
import TaskCard from './TaskCard.vue'
import type { Task } from '../composables/useDownload'

defineProps<{ tasks: Task[] }>()
const emit = defineEmits<{
  cancel: [string]
  retry: [Task]
  remove: [string]
  'open-folder': [string]
}>()
</script>

<template>
  <div class="list">
    <TaskCard
      v-for="task in tasks"
      :key="task.id"
      :task="task"
      @cancel="emit('cancel', $event)"
      @retry="emit('retry', $event)"
      @remove="emit('remove', $event)"
      @open-folder="emit('open-folder', $event)"
    />
  </div>
</template>

<style scoped>
.list { display: flex; flex-direction: column; gap: 10px; }
</style>
