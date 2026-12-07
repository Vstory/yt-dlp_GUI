/**
 * What a text field does when the caret leaves it.
 *
 * Kept apart from the components so the rule "an illegal value never reaches the config" is a pure
 * function a test can hold onto, rather than a side effect buried in a blur handler.
 */
import { currentPlatform, parseRule, validate } from './validate'
import type { Problem, Platform } from './validate'

export interface Settled {
  /** The value to write, or null to drop the option from the conf. */
  emit: string | null
  /** Set when the draft must stay in the box and nothing may be written. */
  problem: Problem | null
}

export function settle(
  check: string | undefined,
  draft: string,
  platform: Platform = currentPlatform(),
): Settled {
  const text = draft.trim()
  // Clearing a field is the one legal way to say "unset"; it never means "empty string".
  if (text === '') return { emit: null, problem: null }
  const problem = validate(text, parseRule(check), platform)
  return problem ? { emit: null, problem } : { emit: text, problem: null }
}
