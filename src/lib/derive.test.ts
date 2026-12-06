import { describe, expect, it } from 'vitest'
import { apply, defaults, fromOptions, heightDisabled } from './derive'
import type { Derived } from './derive'

const state = (patch: Partial<Derived> = {}): Derived => ({ ...defaults, ...patch })

describe('the format table', () => {
  it('leaves -f unset for the default pick', () => {
    const out = apply(state())
    expect(out['-f']).toBeUndefined()
    expect(out['-x']).toBeUndefined()
  })

  it('caps a merged pick', () => {
    expect(apply(state({ maxHeight: '1080' }))['-f']).toBe(
      'bv*[height<=1080]+ba/b[height<=1080]',
    )
  })

  it('takes the audio track and asks for extraction', () => {
    const out = apply(state({ content: 'audio' }))
    expect(out['-f']).toBe('ba/b')
    expect(out['-x']).toBe(true)
  })

  it('ignores the cap once it is audio only', () => {
    expect(apply(state({ content: 'audio', maxHeight: '720' }))['-f']).toBe('ba/b')
  })

  it('takes a video-only stream', () => {
    expect(apply(state({ content: 'video' }))['-f']).toBe('bv*')
    expect(apply(state({ content: 'video', maxHeight: '480' }))['-f']).toBe('bv*[height<=480]')
  })

  it('lets a custom expression win over both pickers', () => {
    const out = apply(state({ content: 'video', maxHeight: '480', formatExpr: '137+140' }))
    expect(out['-f']).toBe('137+140')
  })

  it('still extracts audio when a custom expression names an audio track', () => {
    expect(apply(state({ content: 'audio', formatExpr: '140' }))['-x']).toBe(true)
  })
})

describe('retry sleep', () => {
  it('writes nothing when off', () => {
    expect(apply(state({ retryMode: 'off' }))['--retry-sleep']).toBeUndefined()
  })

  it('writes a plain number for a fixed delay', () => {
    expect(apply(state({ retryMode: 'fixed', retryStart: '5' }))['--retry-sleep']).toBe('5')
  })

  it('writes a linear ramp', () => {
    expect(apply(state({ retryMode: 'linear', retryStart: '1', retryEnd: '30' }))['--retry-sleep'])
      .toBe('linear=1:30')
  })

  it('writes an exponential ramp', () => {
    expect(apply(state({ retryMode: 'exp' }))['--retry-sleep']).toBe('exp=1:20')
  })

  it('drops the ceiling when it is blank', () => {
    expect(apply(state({ retryMode: 'exp', retryEnd: '' }))['--retry-sleep']).toBe('exp=1')
  })

  it('needs a start value to write anything', () => {
    expect(apply(state({ retryMode: 'exp', retryStart: ' ' }))['--retry-sleep']).toBeUndefined()
  })
})

describe('sleep between videos', () => {
  it('writes one bound alone, which yt-dlp reads as a fixed wait', () => {
    const out = apply(state({ sleepMin: '2' }))
    expect(out['--sleep-interval']).toBe('2')
    expect(out['--max-sleep-interval']).toBeUndefined()
  })

  it('writes both bounds as a range', () => {
    const out = apply(state({ sleepMin: '1', sleepMax: '30' }))
    expect(out['--sleep-interval']).toBe('1')
    expect(out['--max-sleep-interval']).toBe('30')
  })

  it('writes nothing without a minimum', () => {
    expect(apply(state({ sleepMax: '30' }))['--sleep-interval']).toBeUndefined()
  })
})

describe('sponsorblock', () => {
  it('writes nothing when off', () => {
    const out = apply(state({ sponsorMode: 'off', sponsorCategories: ['sponsor'] }))
    expect(out['--sponsorblock-remove']).toBeUndefined()
    expect(out['--sponsorblock-mark']).toBeUndefined()
  })

  it('falls back to the default category set', () => {
    expect(apply(state({ sponsorMode: 'remove' }))['--sponsorblock-remove']).toBe('default')
  })

  it('joins the categories that were picked', () => {
    const out = apply(state({ sponsorMode: 'mark', sponsorCategories: ['sponsor', 'intro'] }))
    expect(out['--sponsorblock-mark']).toBe('sponsor,intro')
  })

  it('drops names it does not know', () => {
    const out = apply(state({ sponsorMode: 'remove', sponsorCategories: ['sponsor', 'bogus'] }))
    expect(out['--sponsorblock-remove']).toBe('sponsor')
  })

  it('never writes both modes at once', () => {
    const out = apply(state({ sponsorMode: 'mark', sponsorCategories: ['outro'] }))
    expect(out['--sponsorblock-remove']).toBeUndefined()
    expect(out['--sponsorblock-mark']).toBe('outro')
  })
})

describe('reading values the panel did not write', () => {
  it('recovers a capped merged pick', () => {
    expect(fromOptions({ '-f': 'bv*[height<=720]+ba/b[height<=720]' })).toMatchObject({
      content: 'both',
      maxHeight: '720',
    })
  })

  it('recovers audio from -x alone', () => {
    expect(fromOptions({ '-x': true })).toMatchObject({ content: 'audio' })
  })

  it('keeps an expression it cannot translate', () => {
    expect(fromOptions({ '-f': '137+140' })).toEqual({ formatExpr: '137+140' })
  })

  it('collapses an explicit all-minus-filler to the default set', () => {
    expect(fromOptions({ '--sponsorblock-remove': 'all,-filler' })).toMatchObject({
      sponsorMode: 'remove',
      sponsorCategories: [],
    })
  })

  it('recovers a retry ramp', () => {
    expect(fromOptions({ '--retry-sleep': 'linear=2:40' })).toMatchObject({
      retryMode: 'linear',
      retryStart: '2',
      retryEnd: '40',
    })
  })

  it('recovers a fixed retry delay', () => {
    expect(fromOptions({ '--retry-sleep': '3' })).toMatchObject({
      retryMode: 'fixed',
      retryStart: '3',
    })
  })

  it('round-trips every shape the table can produce', () => {
    const shapes = [
      state({ maxHeight: '1080' }),
      state({ content: 'audio' }),
      state({ content: 'video' }),
      state({ content: 'video', maxHeight: '480' }),
    ]
    for (const shape of shapes) {
      expect(fromOptions(apply(shape))).toMatchObject({
        content: shape.content,
        maxHeight: shape.content === 'audio' ? '' : shape.maxHeight,
      })
    }
  })
})

describe('the height picker goes inert', () => {
  it('when the pick is audio only', () => {
    expect(heightDisabled(state({ content: 'audio' }))).toBe(true)
  })

  it('when a custom expression has taken over', () => {
    expect(heightDisabled(state({ formatExpr: '137' }))).toBe(true)
  })

  it('and stays live otherwise', () => {
    expect(heightDisabled(state({ maxHeight: '720' }))).toBe(false)
  })
})
