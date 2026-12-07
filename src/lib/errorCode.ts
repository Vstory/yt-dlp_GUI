/**
 * Turns whatever `invoke` rejected with into the code the locale files carry.
 *
 * Two shapes arrive here. The file layer has always sent `E_CODE|detail`; the rule table adds
 * `E_OPTION_INVALID:<flag>:<rule>`, which has to keep its two arguments — the message names the row
 * that is wrong and repeats the rule's own sentence underneath it.
 */
export interface DecodedError {
  code: string
  flag?: string
  rule?: string
}

export function decodeError(raw: unknown): DecodedError {
  const text = String(raw)
  if (text.startsWith('E_OPTION_INVALID:')) {
    const [, flag, rule] = text.split(':')
    return { code: 'E_OPTION_INVALID', flag, rule }
  }
  return { code: text.split('|')[0] }
}
