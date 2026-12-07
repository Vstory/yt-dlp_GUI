/**
 * Per-group tallies for the collapsed headers: how many rows in this group carry a value, and how
 * many hold a value the rules would refuse.
 *
 * Both numbers have to be readable while the group is shut, which is the whole reason they exist:
 * a closed group must not be able to hide a mistake. The sidebar badge counts the same set of wrong
 * rows, so the two can never disagree.
 *
 * The sidebar counts every wrong key; a group counts the keys its own rows can write. Derived rows
 * write keys that have no row of their own (`-f`, `--sponsorblock-mark`), so those are mapped here —
 * otherwise "Format" would report 0 while `-f` sits wrong in the conf.
 */
import { isSet, panel } from './options'
import type { DerivedField, Group, ManagedKey, YtdlpOptions } from './options'
import type { InvalidOption } from './invalid'

/** The keys each derived control owns; `derive.ts` is what actually writes them. */
const DERIVED_WRITES: Record<DerivedField, ManagedKey[]> = {
  content: ['-f', '-x'],
  maxHeight: ['-f'],
  formatExpr: ['-f'],
  retry: ['--retry-sleep'],
  sleep: ['--sleep-interval', '--max-sleep-interval'],
  sponsor: ['--sponsorblock-remove', '--sponsorblock-mark'],
  categories: ['--sponsorblock-remove', '--sponsorblock-mark'],
}

/** Every key the rows of one group can put into the conf, without duplicates. */
export function keysOf(group: Group): ManagedKey[] {
  const keys = new Set<ManagedKey>()
  for (const row of panel[group]) {
    if (row.kind === 'managed') keys.add(row.key)
    else for (const key of DERIVED_WRITES[row.field]) keys.add(key)
  }
  return [...keys]
}

export interface GroupTally {
  /** Rows in this group that carry a value of their own. */
  set: number
  /** Rows in this group the rules would refuse. */
  bad: number
}

export function tallyOf(group: Group, options: YtdlpOptions, invalid: InvalidOption[]): GroupTally {
  const keys = keysOf(group)
  const bad = new Set(invalid.map((entry) => entry.key as string))
  return {
    set: keys.filter((key) => isSet(options[key])).length,
    bad: keys.filter((key) => bad.has(key)).length,
  }
}

/** Groups that must open on their own: the ones holding a refused value. */
export function groupsWithProblems(invalid: InvalidOption[]): Group[] {
  const bad = new Set(invalid.map((entry) => entry.key as string))
  const out: Group[] = []
  for (const group of Object.keys(panel) as Group[]) {
    if (keysOf(group).some((key) => bad.has(key))) out.push(group)
  }
  return out
}
