import { describe, expect, it } from 'vitest'
import { counts, filterByTab, finished, running, startable, tabOf } from './tasks'
import type { Task, TaskStatus } from '../composables/useDownload'

function task(id: string, status: TaskStatus): Task {
  return {
    id,
    title: id,
    status,
    percent: null,
    speedBps: null,
    etaSec: null,
    downloadedBytes: null,
    totalBytes: null,
    outPath: null,
    cancelled: status === 'cancelled',
  }
}

const sample: Task[] = [
  task('a', 'downloading'),
  task('b', 'interrupted'),
  task('c', 'done'),
  task('d', 'failed'),
  task('e', 'cancelled'),
]

describe('tabOf', () => {
  it('puts interrupted with active and cancelled with failed', () => {
    expect(tabOf('downloading')).toBe('active')
    expect(tabOf('interrupted')).toBe('active')
    expect(tabOf('done')).toBe('done')
    expect(tabOf('failed')).toBe('failed')
    expect(tabOf('cancelled')).toBe('failed')
  })
})

describe('filterByTab', () => {
  it('returns the list untouched for all', () => {
    expect(filterByTab(sample, 'all')).toHaveLength(5)
  })

  it('buckets each status exactly once', () => {
    expect(filterByTab(sample, 'active').map((t) => t.id)).toEqual(['a', 'b'])
    expect(filterByTab(sample, 'done').map((t) => t.id)).toEqual(['c'])
    expect(filterByTab(sample, 'failed').map((t) => t.id)).toEqual(['d', 'e'])
  })

  it('every task lands in exactly one non-all bucket', () => {
    const total = (['active', 'done', 'failed'] as const).reduce(
      (sum, tab) => sum + filterByTab(sample, tab).length,
      0,
    )
    expect(total).toBe(sample.length)
  })

  it('is empty for an empty list', () => {
    expect(filterByTab([], 'active')).toEqual([])
  })
})

describe('counts', () => {
  it('counts over the whole list', () => {
    expect(counts(sample)).toEqual({ all: 5, active: 2, done: 1, failed: 2 })
  })

  it('zeroes every bucket for an empty list', () => {
    expect(counts([])).toEqual({ all: 0, active: 0, done: 0, failed: 0 })
  })
})

describe('bulk action scopes', () => {
  it('startable skips running and done', () => {
    expect(startable(sample).map((t) => t.id)).toEqual(['b', 'd', 'e'])
  })

  it('running only takes downloading', () => {
    expect(running(sample).map((t) => t.id)).toEqual(['a'])
  })

  it('finished takes everything else', () => {
    expect(finished(sample).map((t) => t.id)).toEqual(['b', 'c', 'd', 'e'])
  })

  it('both bulk actions are inert on an empty list', () => {
    expect(startable([])).toEqual([])
    expect(running([])).toEqual([])
  })
})
