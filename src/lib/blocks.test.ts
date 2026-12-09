import { describe, expect, it } from 'vitest'
import {
  fieldCategories,
  fieldNames,
  fieldsOf,
  implicationFor,
  insertAt,
  parseBytes,
  parseProxy,
  parseRetries,
  snippetFor,
  syntaxGroups,
  templateProblems,
  typePrefixBlocks,
} from './blocks'
import { checkOf, parseRule, validate } from './validate'
import type { ManagedKey } from './options'
import blockSyntax from '../shared/blockSyntax.json'

describe('inserting a chip', () => {
  it('lands at the caret and leaves the rest of the box alone', () => {
    const result = insertAt('%(id)s.%(ext)s', 6, 6, '%(title)s')
    expect(result.text).toBe('%(id)s%(title)s.%(ext)s')
    expect(result.caret).toBe(15)
  })

  it('replaces a selection instead of doubling it', () => {
    const result = insertAt('%(id)s.%(ext)s', 0, 6, '%(title)s')
    expect(result.text).toBe('%(title)s.%(ext)s')
    expect(result.caret).toBe(9)
  })

  it('clamps a caret that outlived the text it pointed at', () => {
    const result = insertAt('ab', 99, 99, 'c')
    expect(result.text).toBe('abc')
    expect(result.caret).toBe(3)
  })
})

describe('what yt-dlp would swallow', () => {
  it('says nothing about a correct template', () => {
    expect(templateProblems('%(uploader)s/%(title)s [%(id)s].%(ext)s')).toEqual([])
  })

  it('names a misspelt field and the one meant', () => {
    expect(templateProblems('%(titel)s.%(ext)s')).toEqual([
      { kind: 'unknown-field', token: 'titel', suggestion: 'title' },
    ])
  })

  it('says nothing about a field used with a date format or a default', () => {
    expect(templateProblems('%(upload_date>%Y-%m-%d|未知)s')).toEqual([])
  })

  it('lets the whole record through', () => {
    expect(templateProblems('%(.{id,title})s')).toEqual([])
  })

  it('catches a file-type prefix that is not one', () => {
    expect(templateProblems('thumnail:%(title)s.%(ext)s')).toEqual([
      { kind: 'unknown-prefix', token: 'thumnail' },
    ])
  })

  it('treats a Windows drive letter as a path, not a prefix', () => {
    expect(templateProblems('D:\\out\\%(title)s.%(ext)s')).toEqual([])
  })

  it('wants a conversion after the bracket', () => {
    expect(templateProblems('%(title).%(ext)s')).toEqual([{ kind: 'missing-type', token: '%(title)' }])
  })
})

describe('the field list', () => {
  it('places every field in a drawer', () => {
    const placed = fieldCategories.flatMap((category) => fieldsOf(category))
    expect(placed.sort()).toEqual([...fieldNames].sort())
  })

  it('keeps the fields the common templates need', () => {
    for (const name of ['title', 'id', 'ext', 'uploader', 'upload_date', 'resolution', 'playlist_index']) {
      expect(fieldNames).toContain(name)
    }
  })

  it('wraps a field the way yt-dlp spells it', () => {
    expect(snippetFor('upload_date')).toBe('%(upload_date)s')
  })
})

/**
 * A chip that the row's own rule refuses turns red the moment it is clicked, which reads as a bug in
 * the panel. Same guarantee the manifest's `suggest` lists get.
 */
describe('every offered chip', () => {
  const keys = Object.keys(blockSyntax) as string[]

  it.each(keys)('passes the rule %s is checked against', (key) => {
    const managed = key as ManagedKey
    const rule = parseRule(checkOf(managed))
    const blocks = [
      ...syntaxGroups(key === '-f' ? 'formatExpr' : managed).flatMap((group) => group.blocks),
      ...typePrefixBlocks(managed),
    ]
    for (const block of blocks) {
      expect(validate(block.insert, rule, 'posix'), `${key} offers ${block.insert}`).toBeNull()
    }
  })

  it('offers the format vocabulary on the derived row that writes -f', () => {
    expect(syntaxGroups('formatExpr').map((group) => group.id)).toEqual([
      'selector',
      'filter',
      'join',
    ])
  })
})

describe('reading a value back', () => {
  it('counts a K as 1024, the way yt-dlp does', () => {
    expect(parseBytes('500K')).toBe(512000)
    expect(parseBytes('4.2M')).toBe(Math.round(4.2 * 1024 ** 2))
    expect(parseBytes('1')).toBe(1)
  })

  it('refuses what yt-dlp refuses', () => {
    expect(parseBytes('500X')).toBeNull()
    expect(parseBytes('fast')).toBeNull()
  })

  it('reads retries and the word for unlimited', () => {
    expect(parseRetries('3')).toBe(3)
    expect(parseRetries('infinite')).toBe('infinite')
    expect(parseRetries('INFINITE')).toBe('infinite')
    expect(parseRetries('-1')).toBeNull()
  })

  it('takes a proxy apart', () => {
    expect(parseProxy('socks5://127.0.0.1:1080')).toEqual({
      scheme: 'socks5',
      host: '127.0.0.1',
      port: '1080',
    })
    expect(parseProxy('http://proxy.local:7890')).toEqual({
      scheme: 'http',
      host: 'proxy.local',
      port: '7890',
    })
    expect(parseProxy('127.0.0.1:1080')).toBeNull()
  })
})

describe('what a value means once yt-dlp reads it', () => {
  it('turns a rate into the bytes per second it really is', () => {
    expect(implicationFor('-r', '500K')).toEqual({ kind: 'rate', min: 512000 })
    expect(implicationFor('-r', '4.2M')).toEqual({ kind: 'rate', min: Math.round(4.2 * 1024 ** 2) })
  })

  it('reads a rate range as a range', () => {
    expect(implicationFor('-r', '500K-1M')).toEqual({ kind: 'rate', min: 512000, max: 1048576 })
  })

  it('says nothing about a rate it cannot parse', () => {
    expect(implicationFor('-r', 'fast')).toBeNull()
    expect(implicationFor('-r', '500K-fast')).toBeNull()
  })

  // A plain count is already the whole message; only the word for „no limit" needs spelling out.
  it('speaks up for an unlimited retry count and stays quiet for a number', () => {
    expect(implicationFor('-R', 'infinite')).toEqual({ kind: 'retries', value: 'infinite' })
    expect(implicationFor('-R', '3')).toBeNull()
  })

  it('takes a proxy apart so the three parts are visible', () => {
    expect(implicationFor('--proxy', 'socks5h://127.0.0.1:1080')).toEqual({
      kind: 'proxy',
      scheme: 'socks5h',
      host: '127.0.0.1',
      port: '1080',
    })
    expect(implicationFor('--proxy', 'not a proxy')).toBeNull()
  })

  it('has nothing to say about rows whose value speaks for itself', () => {
    for (const key of ['-o', '-f', 'formatExpr', '-S', '--sub-langs', '--audio-quality'] as const) {
      expect(implicationFor(key, '500K'), key).toBeNull()
    }
  })

  it('has nothing to say about an empty box', () => {
    expect(implicationFor('-r', '  ')).toBeNull()
  })
})
