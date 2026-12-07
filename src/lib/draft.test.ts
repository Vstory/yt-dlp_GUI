import { describe, expect, it } from 'vitest'
import { settle } from './draft'
import { problemText } from './validateText'

const win = 'windows' as const

describe('settle', () => {
  it('writes a legal value', () => {
    expect(settle('int:1..inf', '8')).toEqual({ emit: '8', problem: null })
  })

  it('trims what it writes', () => {
    expect(settle('proxy', ' http://127.0.0.1:7890 ')).toEqual({
      emit: 'http://127.0.0.1:7890',
      problem: null,
    })
  })

  it('hands back the problem and no value when the draft is illegal', () => {
    const result = settle('int:1..inf', '0')
    expect(result.emit).toBeNull()
    expect(result.problem?.rule).toBe('int')
  })

  it('treats a cleared field as unset rather than as an empty string', () => {
    expect(settle('int:1..inf', '')).toEqual({ emit: null, problem: null })
    expect(settle('int:1..inf', '   ')).toEqual({ emit: null, problem: null })
  })

  it('lets a key without a rule through untouched', () => {
    expect(settle(undefined, 'bv*+ba/b')).toEqual({ emit: 'bv*+ba/b', problem: null })
  })

  it('keeps the platform-specific rules apart', () => {
    expect(settle('path', 'C:\\a:b', win).problem?.rule).toBe('path')
    expect(settle('path', 'C:\\Users\\me', win).problem).toBeNull()
  })
})

describe('describe', () => {
  it('names the rule under config.invalid', () => {
    expect(problemText({ rule: 'proxy' }).key).toBe('config.invalid.proxy')
  })

  it('carries the lower bound for a number', () => {
    expect(problemText({ rule: 'int', min: 1 })).toEqual({
      key: 'config.invalid.int',
      params: { min: '1' },
    })
  })

  it('spells out the choices for an enum', () => {
    expect(problemText({ rule: 'enum', choices: ['mp3', 'm4a'] }).params.list).toBe('mp3, m4a')
  })

  it('spells out the fixed lists for a runtime or a component source', () => {
    expect(problemText({ rule: 'runtime' }).params.list).toContain('quickjs')
    expect(problemText({ rule: 'remote' }).params.list).toContain('ejs:github')
  })
})
