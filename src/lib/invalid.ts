/**
 * Which stored options the rules would refuse today.
 *
 * The panel stops an illegal value at the field, so this list only fills up from the ways a value can
 * arrive without passing it: a conf written by an older build, an import, a hand edit. Both the
 * sidebar badge and the download gate read it, so they can never disagree about how many rows are
 * wrong.
 */
import { rows } from './options'
import { checkOf, currentPlatform, parseRule, validate } from './validate'
import type { Problem, Platform } from './validate'
import type { ManagedKey, OptionValue, RowSpec, YtdlpOptions } from './options'

export interface InvalidOption {
  key: ManagedKey
  value: string
  problem: Problem
}

/** The other direction of `RowSpec.alias`: the long spelling on a conf line back to the manifest key. */
export function keyForFlag(flag: string): ManagedKey | null {
  for (const [key, spec] of Object.entries(rows) as [ManagedKey, RowSpec][]) {
    if (key === flag || spec.alias === flag) return key
  }
  return null
}

export function invalidOptions(
  options: YtdlpOptions,
  platform: Platform = currentPlatform(),
): InvalidOption[] {
  const out: InvalidOption[] = []
  for (const [key, value] of Object.entries(options) as [ManagedKey, OptionValue][]) {
    // A flag has no value to judge; `true`/`false` are the whole of its domain.
    if (typeof value !== 'string') continue
    const problem = validate(value, parseRule(checkOf(key)), platform)
    if (problem) out.push({ key, value, problem })
  }
  return out
}
