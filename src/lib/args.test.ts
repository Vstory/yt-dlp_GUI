import { describe, expect, it } from 'vitest'
import { splitArgs } from './args'

describe('splitArgs', () => {
  it('splits on whitespace', () => {
    expect(splitArgs('-f  22  --no-write-subs')).toEqual(['-f', '22', '--no-write-subs'])
  })

  it('keeps a quoted value in one piece', () => {
    expect(splitArgs('--add-headers "User-Agent: Mozilla/5.0"')).toEqual([
      '--add-headers',
      'User-Agent: Mozilla/5.0',
    ])
  })

  it('returns nothing for an empty box', () => {
    expect(splitArgs('   ')).toEqual([])
  })
})
