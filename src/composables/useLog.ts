import { ref } from 'vue'

const MAX_LOG_LINES = 800

/** One panel for both: download chatter (`dl://log`) and probe diagnostics. */
export const logLines = ref<string[]>([])

export function pushLog(text: string) {
  for (const line of text.split('\n')) {
    if (!line.trim()) continue
    logLines.value.push(line)
  }
  if (logLines.value.length > MAX_LOG_LINES) {
    logLines.value.splice(0, logLines.value.length - MAX_LOG_LINES)
  }
}
