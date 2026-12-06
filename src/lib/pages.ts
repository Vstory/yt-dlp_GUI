/** Page ids are shared by the sidebar, App.vue and every view's `v-show` guard. */
export type Page = 'new' | 'all' | 'active' | 'done' | 'failed' | 'config' | 'logs'

export const TASK_PAGES = ['all', 'active', 'done', 'failed'] as const
