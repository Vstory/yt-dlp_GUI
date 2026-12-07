import { describe, expect, it } from 'vitest'
import { checkOf, parseRule, validate } from './validate'
import type { Platform } from './validate'

const win: Platform = 'windows'
const posix: Platform = 'posix'

function judge(check: string, value: string, platform: Platform = posix) {
  return validate(value, parseRule(check), platform)
}

describe('parseRule', () => {
  it('reads a single-value enum', () => {
    expect(parseRule('enum:jpg|png')).toEqual({ id: 'enum', choices: ['jpg', 'png'] })
  })

  it('reads the list and rule-chain variants of an enum', () => {
    expect(parseRule('enumlist:mp4|mkv').choices).toEqual(['mp4', 'mkv'])
    expect(parseRule('enumrules:mp4|m4a').id).toBe('enumrules')
  })

  it('reads an inclusive range and treats inf as unbounded', () => {
    expect(parseRule('int:1..16')).toEqual({ id: 'int', min: 1, max: 16 })
    expect(parseRule('int:1..inf')).toEqual({ id: 'int', min: 1, max: Number.POSITIVE_INFINITY })
  })

  it('falls back to free for an undeclared rule', () => {
    expect(parseRule(undefined).id).toBe('free')
  })

  it('falls back to free for a rule name it does not know', () => {
    // A typo in the JSON must not lock a row shut.
    expect(parseRule('nonsense').id).toBe('free')
  })
})

describe('the declared checks follow yt-dlp', () => {
  it('lets concurrent fragments go past the GUI suggestion', () => {
    expect(checkOf('-N')).toBe('int:1..inf')
  })

  it('keeps the rules that are wider than an integer or an enum', () => {
    expect(checkOf('--audio-quality')).toBe('quality')
    expect(checkOf('--sub-langs')).toBe('langs')
    expect(checkOf('--remux-video')).toBe('enumrules:avi|flv|gif|mkv|mov|mp4|webm|aac|aiff|alac|flac|m4a|mka|mp3|ogg|opus|vorbis|wav')
    expect(checkOf('--convert-subs')).toBe('enum:ass|lrc|srt|vtt|none')
  })
})

describe('free', () => {
  it('accepts anything on one line', () => {
    expect(judge('free', 'bv*+ba/b')).toBeNull()
    expect(judge('free', 'res:720,fps')).toBeNull()
  })

  it('refuses a line break that would grow a second conf line', () => {
    expect(judge('free', 'a\n--ignore-config')?.rule).toBe('linebreak')
  })

  it('refuses a double quote the conf writer cannot escape', () => {
    expect(judge('free', 'a"b')?.rule).toBe('quote')
  })

  it('treats blank as unset', () => {
    expect(judge('free', '   ')).toBeNull()
  })
})

describe('enum', () => {
  const rule = 'enum:best|aac|alac|flac|m4a|mp3|opus|vorbis|wav' // --audio-format

  it('accepts a listed choice', () => expect(judge(rule, 'mp3')).toBeNull())

  it('accepts a value around spaces', () => expect(judge(rule, ' mp3 ')).toBeNull())

  it('refuses an unlisted choice', () => {
    expect(judge(rule, 'ogg')).toEqual({ rule: 'enum', choices: expect.any(Array) })
  })

  it('accepts none where yt-dlp lets you switch conversion off', () => {
    expect(judge('enum:ass|lrc|srt|vtt|none', 'none')).toBeNull()
    expect(judge('enum:jpg|png|webp|none', 'none')).toBeNull()
  })
})

describe('enumlist', () => {
  const rule = 'enumlist:avi|flv|mkv|mov|mp4|webm' // --merge-output-format

  it('accepts a single container', () => expect(judge(rule, 'mp4')).toBeNull())

  it('accepts the documented slash list', () => expect(judge(rule, 'mp4/mkv')).toBeNull())

  it('refuses a container yt-dlp cannot merge into', () => {
    expect(judge(rule, 'ogg')).toEqual({ rule: 'enumlist', choices: expect.any(Array) })
  })

  it('refuses an empty segment', () => expect(judge(rule, 'mp4//mkv')?.rule).toBe('enumlist'))
})

describe('enumrules', () => {
  const rule =
    'enumrules:avi|flv|gif|mkv|mov|mp4|webm|aac|aiff|alac|flac|m4a|mka|mp3|ogg|opus|vorbis|wav'

  it('accepts a plain container', () => expect(judge(rule, 'mkv')).toBeNull())

  it('accepts the documented rule chain', () => {
    expect(judge(rule, 'aac>m4a/mov>mp4/mkv')).toBeNull()
  })

  it('refuses an unknown container inside a rule', () => {
    expect(judge(rule, 'aac>xyz')?.rule).toBe('enumrules')
  })

  it('refuses an empty chain segment', () => expect(judge(rule, 'mkv//mp4')?.rule).toBe('enumrules'))
})

describe('int', () => {
  const rule = 'int:1..inf' // --concurrent-fragments

  it('accepts the documented default', () => expect(judge(rule, '1')).toBeNull())

  it('accepts a value well past the suggestion chips', () => {
    // yt-dlp sets no ceiling; the GUI only suggests 1/4/8/16.
    expect(judge(rule, '32')).toBeNull()
  })

  it('refuses zero, a negative and a non-number', () => {
    expect(judge(rule, '0')?.rule).toBe('int')
    expect(judge(rule, '-4')?.rule).toBe('int')
    expect(judge(rule, 'abc')?.rule).toBe('int')
  })

  it('still enforces a declared ceiling', () => {
    expect(judge('int:1..16', '16')).toBeNull()
    expect(judge('int:1..16', '17')?.rule).toBe('int')
  })
})

describe('num', () => {
  const rule = 'num:0..inf' // --socket-timeout

  it('accepts an integer and a decimal', () => {
    expect(judge(rule, '20')).toBeNull()
    expect(judge(rule, '2.5')).toBeNull()
  })

  it('accepts zero', () => expect(judge(rule, '0')).toBeNull())

  it('refuses a negative value and a word', () => {
    expect(judge(rule, '-1')?.rule).toBe('num')
    expect(judge(rule, 'fast')?.rule).toBe('num')
  })
})

describe('quality', () => {
  const rule = 'quality' // --audio-quality

  it('accepts the VBR scale including both ends', () => {
    for (const value of ['0', '5', '10']) expect(judge(rule, value), value).toBeNull()
  })

  it('accepts a bitrate, which the docs allow instead of the scale', () => {
    expect(judge(rule, '128K')).toBeNull()
    expect(judge(rule, '192k')).toBeNull()
  })

  it('refuses a value off the scale and a negative', () => {
    expect(judge(rule, '11')?.rule).toBe('quality')
    expect(judge(rule, '-1')?.rule).toBe('quality')
  })

  it('refuses a word', () => expect(judge(rule, 'best')?.rule).toBe('quality'))
})

describe('rate', () => {
  const rule = 'rate'

  it('accepts the documented shapes', () => {
    for (const value of ['5M', '500K', '50K-2M', '1.5M', '1000', '100k']) {
      expect(judge(rule, value), value).toBeNull()
    }
  })

  it('refuses a bare unit and a negative rate', () => {
    expect(judge(rule, 'M')?.rule).toBe('rate')
    expect(judge(rule, '-5M')?.rule).toBe('rate')
  })

  it('refuses a lone separator', () => expect(judge(rule, '-')?.rule).toBe('rate'))
})

describe('retries', () => {
  const rule = 'retries'

  it('accepts a count and the infinite spelling', () => {
    expect(judge(rule, '10')).toBeNull()
    expect(judge(rule, '0')).toBeNull()
    expect(judge(rule, 'infinite')).toBeNull()
  })

  it('refuses a negative count', () => expect(judge(rule, '-1')?.rule).toBe('retries'))

  it('refuses a word that is not infinite', () => expect(judge(rule, 'many')?.rule).toBe('retries'))
})

describe('sleep', () => {
  const rule = 'sleep' // --retry-sleep [TYPE:]EXPR

  it('accepts a plain number of seconds', () => {
    expect(judge(rule, '1')).toBeNull()
    expect(judge(rule, '0.5')).toBeNull()
  })

  it('accepts the documented linear and exp expressions', () => {
    expect(judge(rule, 'linear=1::2')).toBeNull()
    expect(judge(rule, 'exp=1:20')).toBeNull()
  })

  it('accepts the retry-type prefix', () => {
    for (const value of ['http:1', 'fragment:exp=1:20', 'file_access:2', 'extractor:1']) {
      expect(judge(rule, value), value).toBeNull()
    }
  })

  it('refuses an unknown type and a malformed expression', () => {
    expect(judge(rule, 'network:1')?.rule).toBe('sleep')
    expect(judge(rule, 'exp=')?.rule).toBe('sleep')
    expect(judge(rule, 'linear=abc')?.rule).toBe('sleep')
  })
})

describe('proxy', () => {
  const rule = 'proxy'

  it('accepts the supported schemes', () => {
    for (const value of ['http://127.0.0.1:1080', 'socks5://h:1', 'socks5h://h:1', 'https://h']) {
      expect(judge(rule, value), value).toBeNull()
    }
  })

  it('refuses a host without a scheme', () => expect(judge(rule, '127.0.0.1:7890')?.rule).toBe('proxy'))

  it('refuses an unsupported scheme', () => expect(judge(rule, 'ftp://h')?.rule).toBe('proxy'))
})

describe('path and template differ by platform', () => {
  it('accepts a Windows drive letter on Windows', () => {
    expect(judge('path', 'C:\\Users\\me\\Downloads', win)).toBeNull()
    expect(judge('path', 'D:/Media', win)).toBeNull()
  })

  it('accepts a file-type prefix in front of a Windows path', () => {
    expect(judge('path', 'temp:D:\\tmp', win)).toBeNull()
    expect(judge('path', 'home:C:/Media', win)).toBeNull()
  })

  it('refuses a second colon on Windows', () => {
    expect(judge('path', 'C:\\a:b', win)?.rule).toBe('path')
  })

  it('refuses characters Windows cannot carry', () => {
    for (const value of ['a<b', 'a|b', 'a?b', 'a*b']) {
      expect(judge('path', value, win)?.rule, value).toBe('path')
    }
  })

  it('accepts those same characters on POSIX', () => {
    expect(judge('path', '/home/me/a:b', posix)).toBeNull()
    expect(judge('path', '/home/me/a*b', posix)).toBeNull()
  })

  it('lets an output template keep its %(...)s syntax', () => {
    expect(judge('template', '%(title)s [%(id)s].%(ext)s', win)).toBeNull()
    expect(judge('template', 'C:\\out\\%(title)s.%(ext)s', win)).toBeNull()
  })

  it('accepts a typed template', () => {
    expect(judge('template', 'thumbnail:%(title)s.%(ext)s', win)).toBeNull()
  })

  it('still refuses a character the template cannot carry', () => {
    // The row the user edited names the complaint: a template is not a path.
    expect(judge('template', '%(title)s|bad', win)?.rule).toBe('template')
  })
})

describe('langs', () => {
  const rule = 'langs'

  it('accepts tags, lists, all and exclusions', () => {
    for (const value of ['zh-Hans', 'zh-Hans,en', 'all', 'all,-live_chat', 'en,zh-Hans']) {
      expect(judge(rule, value), value).toBeNull()
    }
  })

  it('accepts a regex, which the docs call out explicitly', () => {
    expect(judge(rule, 'en.*,ja')).toBeNull()
  })

  it('refuses an empty item', () => expect(judge(rule, 'en,,zh')?.rule).toBe('langs'))

  it('refuses an item with a space in it', () => expect(judge(rule, 'en zh')?.rule).toBe('langs'))
})

describe('sponsor', () => {
  const mark = 'sponsor:sponsor|intro|outro|selfpromo|preview|filler|interaction|music_offtopic|all|default'

  it('accepts a category and a list', () => {
    expect(judge(mark, 'sponsor')).toBeNull()
    expect(judge(mark, 'sponsor,selfpromo')).toBeNull()
  })

  it('accepts all and an exclusion', () => {
    expect(judge(mark, 'all')).toBeNull()
    expect(judge(mark, 'all,-preview')).toBeNull()
  })

  it('refuses a category that does not exist', () => {
    expect(judge(mark, 'ads')?.rule).toBe('sponsor')
    expect(judge(mark, 'sponsor,,intro')?.rule).toBe('sponsor')
  })
})

describe('runtime and remote components', () => {
  it('accepts the four documented runtimes, with or without a path', () => {
    for (const value of ['deno', 'node', 'quickjs', 'bun', 'node:C:\\bin']) {
      expect(judge('runtime', value), value).toBeNull()
    }
  })

  it('refuses a runtime yt-dlp does not know', () => {
    expect(judge('runtime', 'python')?.rule).toBe('runtime')
  })

  it('accepts the two documented component sources', () => {
    expect(judge('remote', 'ejs:github')).toBeNull()
    expect(judge('remote', 'ejs:npm')).toBeNull()
  })

  it('refuses a bare component name', () => expect(judge('remote', 'npm')?.rule).toBe('remote'))
})
