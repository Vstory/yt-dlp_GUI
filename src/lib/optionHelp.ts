/**
 * yt-dlp's own default for a row, read from the help text the panel shows.
 *
 * It is a placeholder, not a value: an empty box that says `10` tells the user what happens if they
 * leave it alone, without writing anything into their conf. Only five rows name a default in help;
 * the rest keep the example value their control was written with.
 */
import help from '../shared/optionHelp.json'
import type { ManagedKey } from './options'

const DEFAULTS = new Map<string, string>(
  Object.entries((help as { options: Record<string, { default?: string }> }).options)
    .filter(([, entry]) => entry.default !== undefined && entry.default !== '')
    .map(([key, entry]) => [key, entry.default as string]),
)

export function defaultOf(key: ManagedKey): string | undefined {
  return DEFAULTS.get(key)
}
