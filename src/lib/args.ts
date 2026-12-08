/**
 * Splits the temporary-parameter box into argv entries. Mirrors `plan::split_line` on the Rust
 * side: double quotes group, everything else splits on whitespace. Nothing is validated here —
 * yt-dlp is the only authority on what an argument means, and its complaint reaches the page.
 */
export function splitArgs(text: string): string[] {
  const out: string[] = []
  let current = ''
  let quoted = false
  for (const ch of text) {
    if (ch === '"') {
      quoted = !quoted
    } else if (!quoted && /\s/.test(ch)) {
      if (current) out.push(current)
      current = ''
    } else {
      current += ch
    }
  }
  if (current) out.push(current)
  return out
}
