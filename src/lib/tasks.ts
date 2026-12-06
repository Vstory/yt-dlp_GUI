import type { Task, TaskStatus } from '../composables/useDownload'

/** The four sidebar buckets. Kept as its own type so views never spell the strings twice. */
export type TaskTab = 'all' | 'active' | 'done' | 'failed'

/**
 * `interrupted` sits with `active`: it means "the child died with the last session, the file is
 * still unfinished", which is the same next action as a running task (wait or retry), not a failure.
 * `cancelled` sits with `failed` for the same reason in reverse -- both are "not finished, retry
 * gets you there", and a fifth bucket would cost more sidebar space than it explains.
 */
const TAB_OF: Record<TaskStatus, TaskTab> = {
  downloading: 'active',
  interrupted: 'active',
  done: 'done',
  failed: 'failed',
  cancelled: 'failed',
}

export function tabOf(status: TaskStatus): TaskTab {
  return TAB_OF[status]
}

export function filterByTab(tasks: Task[], tab: TaskTab): Task[] {
  if (tab === 'all') return tasks
  return tasks.filter((task) => TAB_OF[task.status] === tab)
}

/** Counts are over the whole list, never over the filtered one: their job is "what else is there". */
export function counts(tasks: Task[]): Record<TaskTab, number> {
  const result: Record<TaskTab, number> = { all: tasks.length, active: 0, done: 0, failed: 0 }
  for (const task of tasks) result[TAB_OF[task.status]] += 1
  return result
}

/** Anything not currently running can be (re)started; retry needs the finished ones excluded. */
export function startable(tasks: Task[]): Task[] {
  return tasks.filter((task) => task.status !== 'downloading' && task.status !== 'done')
}

export function running(tasks: Task[]): Task[] {
  return tasks.filter((task) => task.status === 'downloading')
}

export function finished(tasks: Task[]): Task[] {
  return tasks.filter((task) => task.status !== 'downloading')
}
