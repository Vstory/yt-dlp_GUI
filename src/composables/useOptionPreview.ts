import { ref, watch, type Ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

/** Long enough that a burst of typing starts one run, short enough to feel tied to the box. */
const SETTLE_MS = 400

/**
 * Rows whose value yt-dlp can turn into a result without a download. Kept here so the panel and the
 * derived `-f` row cannot disagree about which ones those are.
 */
const PREVIEWABLE = ['-o', '-P', '-S', '--sub-langs', 'formatExpr']

export function hasPreview(option: string): boolean {
  return PREVIEWABLE.includes(option)
}

export interface Preview {
  line: string | null
  error: string | null
}

/**
 * One preview per settled edit.
 *
 * Each run is a yt-dlp process (0.2–0.7 s on the machines this ships to), so typing must not start
 * one and an unchanged value must never start another. `flush` exists for the moment the box is
 * left: the row commits there, and waiting out the timer would show a result for an older value.
 */
export function useOptionPreview(option: Ref<string>, value: Ref<string>, enabled: Ref<boolean>) {
  const result = ref<Preview | null>(null)
  const busy = ref(false)
  let timer: ReturnType<typeof setTimeout> | null = null
  /** Answers are matched to their question: a slow run must not overwrite a newer one. */
  let seq = 0
  let asked = ''

  function stop() {
    if (timer !== null) {
      clearTimeout(timer)
      timer = null
    }
  }

  async function run() {
    if (!enabled.value) return
    const key = `${option.value}\u0000${value.value}`
    if (key === asked) return
    asked = key
    const mine = ++seq
    busy.value = true
    try {
      const answer = await invoke<Preview>('preview_option', {
        option: option.value,
        value: value.value,
      })
      if (mine === seq) result.value = answer
    } catch (err) {
      // The backend says why in one line; a run that cannot start is worth showing, not hiding.
      if (mine === seq) result.value = { line: null, error: String(err) }
    } finally {
      if (mine === seq) busy.value = false
    }
  }

  watch(
    [option, value, enabled],
    () => {
      if (!enabled.value) {
        stop()
        result.value = null
        asked = ''
        return
      }
      stop()
      timer = setTimeout(() => {
        timer = null
        void run()
      }, SETTLE_MS)
    },
    { immediate: true },
  )

  return {
    result,
    busy,
    flush: () => {
      stop()
      void run()
    },
  }
}
