import { describe, expect, it } from 'vitest'
import { groupsWithProblems, keysOf, tallyOf } from './groups'
import type { InvalidOption } from './invalid'

const bad = (key: InvalidOption['key']): InvalidOption =>
  ({ key, value: 'x', problem: { rule: 'free' } }) as InvalidOption

describe('keysOf', () => {
  /** `-f` and `-x` have no rows of their own; they reach the conf through the first three controls. */
  it('counts the keys a derived row writes', () => {
    expect(keysOf('format')).toContain('-f')
    expect(keysOf('format')).toContain('-x')
  })

  it('lists a key once even when several rows write it', () => {
    const keys = keysOf('format')
    expect(keys.filter((key) => key === '-f')).toEqual(['-f'])
  })

  it('keeps the sponsor keys with the post-processing group that owns them', () => {
    expect(keysOf('post')).toContain('--sponsorblock-mark')
    expect(keysOf('post')).toContain('--sponsorblock-remove')
    expect(keysOf('network')).not.toContain('--sponsorblock-mark')
  })
})

describe('tallyOf', () => {
  it('counts only rows carrying a value', () => {
    expect(tallyOf('download', {}, []).set).toBe(0)
    expect(tallyOf('download', { '-P': '/home/me/videos' }, []).set).toBe(1)
    // `false` is "not set" rather than a value: it is how a cleared flag is stored.
    expect(tallyOf('download', { '--continue': false }, []).set).toBe(0)
  })

  it('counts refused rows separately, and only its own', () => {
    const tally = tallyOf('download', { '-P': '/tmp' }, [bad('-P'), bad('--proxy')])
    expect(tally).toEqual({ set: 1, bad: 1 })
  })
})

describe('groupsWithProblems', () => {
  it('names the group holding the value, not the row', () => {
    expect(groupsWithProblems([bad('--proxy')])).toEqual(['network'])
  })

  /** A derived row's key has no row of its own, so the group it feeds has to be found by key. */
  it('maps a derived key back to its group', () => {
    expect(groupsWithProblems([bad('-f')])).toEqual(['format'])
  })

  it('reports one group even when several of its rows are wrong', () => {
    expect(groupsWithProblems([bad('--proxy'), bad('-N')])).toEqual(['network'])
  })

  it('reports nothing when every value passes', () => {
    expect(groupsWithProblems([])).toEqual([])
  })
})
