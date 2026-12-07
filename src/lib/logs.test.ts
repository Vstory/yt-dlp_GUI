import { describe, expect, it } from 'vitest'
import { clockOf, countBySource, filterEntries, mergeEntries, parseLine } from './logs'
import type { Filter, LogEntry } from './logs'

const NONE: Filter = { source: 'all', levels: new Set(), text: '' }

const parse = (lines: string[], source: 'gui' | 'ytdlp' = 'gui'): LogEntry[] =>
  lines.map((line) => parseLine(line, source)).filter((entry): entry is LogEntry => entry !== null)

describe('parseLine', () => {
  it('reads a GUI line into its four columns', () => {
    expect(parseLine('2026-12-07 10:11:12.345 INFO  conf    logs=/tmp/Logs data=/tmp/Data', 'gui')).toEqual({
      at: '2026-12-07 10:11:12.345',
      level: 'info',
      source: 'gui',
      kind: 'conf',
      text: 'logs=/tmp/Logs data=/tmp/Data',
    })
  })

  it('reads a yt-dlp line the same way, task id and all', () => {
    const entry = parseLine('2026-12-07 10:11:13.001 WARN  t-7f3a  WARNING: falling back', 'ytdlp')
    expect(entry?.level).toBe('warn')
    expect(entry?.kind).toBe('t-7f3a')
    expect(entry?.text).toBe('WARNING: falling back')
  })

  /** A yt-dlp line may be nothing but its marker; an empty text column is still a line. */
  it('keeps a line whose text is empty', () => {
    expect(parseLine('2026-12-07 10:11:13.001 INFO  t-7f3a ', 'ytdlp')?.text).toBe('')
  })

  it('keeps a level this build does not know rather than dropping the line', () => {
    const entry = parseLine('2026-12-07 10:11:13.001 TRACE t-7f3a  something', 'ytdlp')
    expect(entry?.level).toBe('debug')
  })

  it('refuses anything that is not one of our lines', () => {
    expect(parseLine('panic: index out of bounds', 'gui')).toBeNull()
    expect(parseLine('', 'gui')).toBeNull()
    expect(parseLine('2026-12-07 without a time', 'gui')).toBeNull()
  })
})

describe('mergeEntries', () => {
  it('orders the two files into one timeline', () => {
    const gui = parse(['2026-12-07 10:00:02.000 INFO  task    b start'], 'gui')
    const ytdlp = parse(['2026-12-07 10:00:01.000 INFO  t-1     a line'], 'ytdlp')
    expect(mergeEntries([...gui, ...ytdlp]).map((entry) => entry.text)).toEqual(['a line', 'b start'])
  })

  /** The GUI line is what started the run the yt-dlp line belongs to. */
  it('puts the GUI line first when both share a millisecond', () => {
    const gui = parse(['2026-12-07 10:00:01.000 INFO  task    same'], 'gui')
    const ytdlp = parse(['2026-12-07 10:00:01.000 INFO  t-1     same'], 'ytdlp')
    expect(mergeEntries([...ytdlp, ...gui]).map((entry) => entry.source)).toEqual(['gui', 'ytdlp'])
  })

  it('does not reorder the input array', () => {
    const entries = parse(['2026-12-07 10:00:02.000 INFO  b     two', '2026-12-07 10:00:01.000 INFO  a     one'])
    mergeEntries(entries)
    expect(entries[0].text).toBe('two')
  })
})

describe('filterEntries', () => {
  const entries = mergeEntries([
    ...parse(['2026-12-07 10:00:01.000 ERROR cf      bad value', '2026-12-07 10:00:02.000 INFO  task    start'], 'gui'),
    ...parse(['2026-12-07 10:00:03.000 DEBUG t-1     [debug] Command-line config'], 'ytdlp'),
  ])

  it('keeps everything when nothing is pressed', () => {
    expect(filterEntries(entries, NONE)).toHaveLength(3)
  })

  it('filters by source', () => {
    expect(filterEntries(entries, { ...NONE, source: 'gui' })).toHaveLength(2)
    expect(filterEntries(entries, { ...NONE, source: 'ytdlp' })).toHaveLength(1)
  })

  it('filters by any of the pressed levels', () => {
    const levels = new Set<'error' | 'debug'>(['error', 'debug'])
    expect(filterEntries(entries, { ...NONE, levels }).map((entry) => entry.level)).toEqual(['error', 'debug'])
  })

  /** `grep -F`: what the user typed, as typed. A regex would be a second language to learn. */
  it('matches text literally and only on what the line says', () => {
    expect(filterEntries(entries, { ...NONE, text: 'Command-line' })).toHaveLength(1)
    expect(filterEntries(entries, { ...NONE, text: 'command-line' })).toHaveLength(0)
    expect(filterEntries(entries, { ...NONE, text: 'bad value' })).toHaveLength(1)
  })

  it('can find a line by its target or task id', () => {
    expect(filterEntries(entries, { ...NONE, text: 't-1' })).toHaveLength(1)
  })
})

describe('countBySource', () => {
  it('counts what each segment would show', () => {
    const entries = parse(['2026-12-07 10:00:01.000 INFO  a     one', '2026-12-07 10:00:02.000 INFO  b     two'])
    expect(countBySource(entries)).toEqual({ all: 2, gui: 2, ytdlp: 0 })
  })
})

describe('clockOf', () => {
  it('keeps the time of day', () => {
    expect(clockOf('2026-12-07 10:11:12.345')).toBe('10:11:12')
  })
})
