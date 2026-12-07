/**
 * Turns a failed rule into the sentence shown under the field.
 *
 * The message says what the value should look like, not that it is wrong: "Needs a rate like 500K"
 * is actionable, "invalid value" leaves the user guessing.
 */
import type { Problem } from './validate'

export interface ProblemText {
  key: string
  params: Record<string, string>
}

const LISTS: Record<string, string> = {
  runtime: 'deno, node, quickjs, bun',
  remote: 'ejs:npm, ejs:github',
}

export function problemText(problem: Problem): ProblemText {
  const key = `config.invalid.${problem.rule}`
  switch (problem.rule) {
    case 'int':
    case 'num':
      return { key, params: { min: String(problem.min ?? 0) } }
    case 'enum':
    case 'enumlist':
    case 'enumrules':
    case 'sponsor':
      return { key, params: { list: (problem.choices ?? []).join(', ') } }
    case 'runtime':
    case 'remote':
      return { key, params: { list: LISTS[problem.rule] } }
    default:
      return { key, params: {} }
  }
}
