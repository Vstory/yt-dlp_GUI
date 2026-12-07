import { describe, expect, it } from 'vitest'
import { invalidOptions, keyForFlag } from './invalid'
import { decodeError } from './errorCode'

describe('invalidOptions', () => {
  it('finds nothing in a clean profile', () => {
    expect(invalidOptions({ '-N': '8', '--proxy': 'http://127.0.0.1:7890' })).toEqual([])
  })

  it('reports a value the rules refuse, with the key it belongs to', () => {
    const found = invalidOptions({ '-N': '0' })
    expect(found).toHaveLength(1)
    expect(found[0].key).toBe('-N')
    expect(found[0].problem.rule).toBe('int')
  })

  it('leaves flags and unset rows out', () => {
    expect(invalidOptions({ '--no-mtime': true, '--proxy': '' })).toEqual([])
  })

  it('judges by the platform it is given', () => {
    const value = { '-P': '/home/me/Downloads:1' }
    expect(invalidOptions(value, 'windows')).toHaveLength(1)
    expect(invalidOptions(value, 'posix')).toHaveLength(0)
  })
})

describe('keyForFlag', () => {
  it('walks from the long spelling on a conf line back to the manifest key', () => {
    expect(keyForFlag('-N')).toBe('-N')
  })

  it('accepts a key that is already the long spelling', () => {
    expect(keyForFlag('--audio-quality')).toBe('--audio-quality')
  })

  it('returns null for something it has never heard of', () => {
    expect(keyForFlag('--not-a-managed-option')).toBeNull()
  })
})

describe('decodeError', () => {
  it('splits the refusal the file layer sends back', () => {
    expect(decodeError('E_OPTION_INVALID:--audio-quality:quality')).toEqual({
      code: 'E_OPTION_INVALID',
      flag: '--audio-quality',
      rule: 'quality',
    })
  })

  it('keeps the old parameterised codes as they are', () => {
    expect(decodeError('E_CONFIG_BAD_VALUE|--proxy')).toEqual({ code: 'E_CONFIG_BAD_VALUE' })
  })

  it('survives an error that is not a string at all', () => {
    expect(decodeError(new Error('boom')).code).toBe('Error: boom')
  })
})
