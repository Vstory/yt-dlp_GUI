<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { formatBytes } from '../lib/format'
import { useTools } from '../composables/useTools'
import type { MediaInfo, Plan } from '../types'
import type { YtdlpOptions } from '../lib/options'

const props = defineProps<{
  plan: Plan
  media: MediaInfo
  options: YtdlpOptions
  ignoreArchive: boolean
}>()
const emit = defineEmits<{ openConfig: []; changeFormat: [] }>()

const { t } = useI18n()
const { status } = useTools()

/** Sizes come from the format list, not from the plan: `-O` reports `NA` for a merged pick. */
const byId = computed(() => new Map(props.media.formats.map((f) => [f.formatId, f])))
function sizeOf(id: string | undefined): number | null {
  if (!id) return null
  return byId.value.get(id)?.filesize ?? null
}

const ffmpegReady = computed(() => !!status.value?.ffmpeg.found)
const settingCount = computed(() => Object.keys(props.options).length)

const videoText = computed(() => {
  const stream = props.plan.video
  if (!stream) return null
  const size = formatBytes(sizeOf(stream.formatId))
  return [stream.resolution, stream.vcodec, size ? t('plan.approxSize', { size }) : '']
    .filter(Boolean)
    .join(' · ')
})

const audioText = computed(() => {
  const stream = props.plan.audio
  if (!stream) return null
  const rate = byId.value.get(stream.formatId)?.tbr
  const size = formatBytes(sizeOf(stream.formatId))
  const quality = [stream.acodec, rate ? `${Math.round(rate)}k` : ''].filter(Boolean).join(' ')
  const parts = [quality, size ? t('plan.approxSize', { size }) : ''].filter(Boolean)
  if (props.options['-x']) {
    const target = String(props.options['--audio-format'] ?? '')
    parts.push(
      target
        ? t('plan.extractAudio', { format: target, quality: String(props.options['--audio-quality'] ?? '') })
        : t('plan.audioOnly'),
    )
  } else if (props.plan.video && props.plan.ext) {
    parts.push(t('plan.merged', { ext: props.plan.ext }))
  }
  return parts.join(' · ')
})

const subsText = computed(() => {
  const { subs, autoSubs } = props.plan
  if (!subs.length && !autoSubs.length) return t('plan.noSubs')
  const named = [...subs, ...autoSubs.map((lang) => t('plan.autoLang', { lang }))]
  const target = String(props.options['--convert-subs'] ?? '')
  const tail = [
    target ? t('plan.toFormat', { format: target }) : '',
    props.options['--embed-subs'] ? t('plan.embedded') : '',
  ].filter(Boolean)
  return tail.length ? `${named.join(', ')} → ${tail.join(' · ')}` : named.join(', ')
})

const extrasText = computed(() => {
  const items: string[] = []
  if (props.options['--write-thumbnail']) items.push(t('plan.thumb'))
  if (props.options['--embed-thumbnail']) items.push(t('plan.embedThumb'))
  if (props.options['--write-info-json']) items.push('info.json')
  if (props.options['--embed-chapters']) items.push(t('plan.chapters'))
  return items.length ? items.join(' / ') : t('plan.none')
})

const totalBytes = computed(() => {
  const parts = [sizeOf(props.plan.video?.formatId), sizeOf(props.plan.audio?.formatId)].filter(
    (n): n is number => typeof n === 'number' && n > 0,
  )
  return parts.length ? parts.reduce((a, b) => a + b, 0) : null
})

const totalText = computed(() => {
  const size = formatBytes(totalBytes.value)
  const needsFfmpeg = !!props.plan.video && !!props.plan.audio
  const parts = [size ? t('plan.approxSize', { size }) : t('plan.unknownSize')]
  if (needsFfmpeg) parts.push(ffmpegReady.value ? t('plan.mergeFfmpegOk') : t('plan.mergeFfmpegMissing'))
  if (props.ignoreArchive) parts.push(t('plan.archiveOff'))
  return parts.join(' · ')
})

/** The参数 names on the right; they are what the user follows back to the config page. */
const videoParam = computed(() => (props.plan.video ? `format ${props.plan.video.formatId}` : ''))
const audioParam = computed(() => (props.plan.audio ? `format ${props.plan.audio.formatId}` : ''))
const subsParam = computed(() =>
  ['--write-subs', '--write-auto-subs', '--convert-subs', '--embed-subs']
    .filter((key) => props.options[key as keyof YtdlpOptions])
    .join(' '),
)
const extrasParam = computed(() =>
  ['--write-thumbnail', '--embed-thumbnail', '--write-info-json', '--embed-chapters']
    .filter((key) => props.options[key as keyof YtdlpOptions])
    .join(' '),
)
</script>

<template>
  <section class="plan">
    <header>
      <h3>{{ t('plan.title') }}</h3>
      <span class="badge">{{ t('plan.badge', { n: settingCount }) }}</span>
      <button class="linkish push" @click="emit('openConfig')">{{ t('plan.viewConfig') }}</button>
    </header>

    <div v-if="plan.rejectedFormat" class="reject">
      <span>{{ t('plan.rejected', { expr: plan.rejectedFormat }) }}</span>
      <button class="ghost small" @click="emit('changeFormat')">{{ t('plan.changeFormat') }}</button>
    </div>

    <dl>
      <template v-if="videoText">
        <dt>{{ t('plan.video') }}</dt>
        <dd>{{ videoText }}</dd>
        <span class="param">{{ videoParam }}</span>
      </template>
      <template v-if="audioText">
        <dt>{{ t('plan.audio') }}</dt>
        <dd>{{ audioText }}</dd>
        <span class="param">{{ audioParam }}</span>
      </template>
      <template v-if="!videoText && !audioText">
        <dt>{{ t('plan.video') }}</dt>
        <dd>{{ plan.ext ? t('plan.singleFile', { ext: plan.ext }) : t('plan.noPlan') }}</dd>
        <span class="param">{{ plan.ext ?? '' }}</span>
      </template>
      <dt>{{ t('plan.subs') }}</dt>
      <dd>{{ subsText }}</dd>
      <span class="param">{{ subsParam }}</span>
      <dt>{{ t('plan.path') }}</dt>
      <dd class="path" :title="plan.path ?? ''">{{ plan.path ?? t('plan.noPath') }}</dd>
      <span class="param">-P · -o</span>
      <dt>{{ t('plan.extras') }}</dt>
      <dd>{{ extrasText }}</dd>
      <span class="param">{{ extrasParam }}</span>
    </dl>

    <p class="total">{{ t('plan.total') }} {{ totalText }}</p>
  </section>
</template>

<style scoped>
.plan {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 14px 16px; display: flex; flex-direction: column; gap: 10px;
}
header { display: flex; align-items: center; gap: 8px; }
h3 { margin: 0; font-size: 13px; font-weight: 600; }
.badge {
  font-size: 11px; color: var(--muted); border: 1px solid var(--line);
  border-radius: 999px; padding: 1px 8px;
}
.push { margin-left: auto; }
.reject {
  display: flex; align-items: center; gap: 10px; font-size: 12px;
  color: var(--bad); background: color-mix(in srgb, var(--bad) 10%, transparent);
  border: 1px solid color-mix(in srgb, var(--bad) 35%, transparent);
  border-radius: 8px; padding: 8px 10px;
}
.reject span { flex: 1; min-width: 0; }
dl {
  display: grid; grid-template-columns: 44px 1fr auto; gap: 6px 12px;
  margin: 0; font-size: 12px; align-items: baseline;
}
dt { color: var(--muted); }
dd { margin: 0; min-width: 0; }
dd.path { font-family: ui-monospace, Consolas, monospace; font-size: 11.5px; overflow-wrap: anywhere; }
.param { color: var(--muted); font-size: 11px; font-family: ui-monospace, Consolas, monospace; white-space: nowrap; }
.total { margin: 0; font-size: 11.5px; color: var(--muted); }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; cursor: pointer; font-size: 12px;
}
.ghost.small { padding: 2px 8px; flex: none; }
.ghost:hover { border-color: var(--accent); }
.linkish {
  background: transparent; border: 0; color: var(--accent);
  cursor: pointer; font: inherit; font-size: 12px; padding: 0; text-decoration: underline;
}
</style>
