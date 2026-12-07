<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import UrlBar from '../components/UrlBar.vue'
import MediaCard from '../components/MediaCard.vue'
import DownloadBar from '../components/DownloadBar.vue'
import CookiePanel from '../components/CookiePanel.vue'
import { useProbe } from '../composables/useProbe'
import { useDownload } from '../composables/useDownload'
import { hostOf, useCookies } from '../composables/useCookies'
import { useTools } from '../composables/useTools'
import { useConfig } from '../composables/useConfig'

const emit = defineEmits<{ started: []; fixConfig: [] }>()

const { t, te } = useI18n()
const { status } = useTools()
const { media, loading, errorCode, errorDetail, probe } = useProbe()
const { starting, start } = useDownload()
const { files: cookieFiles, matchFor } = useCookies()
const { invalid, focusOn } = useConfig()

const url = ref('')
// Off by default: a cookie file is only worth sending when the site actually asks for it.
const cookiesEnabled = ref(localStorage.getItem('useCookies') === '1')
const cookiePanel = ref(false)
const startError = ref<string | null>(null)
/** The gate: an illegal value in the config is a failed download waiting to happen. */
const blocked = ref(false)
const hint = ref('')
let hintTimer: ReturnType<typeof setTimeout> | undefined

watch(cookiesEnabled, (value) => localStorage.setItem('useCookies', value ? '1' : '0'))

const toolMissing = computed(() => !!status.value && !status.value.ytdlp.found)
const matchedCookie = computed(() => matchFor(url.value))
const errorText = computed(() => (errorCode.value ? localized(errorCode.value) : ''))

/** yt-dlp says one of these when the site wants a signed-in session. */
const needsCookie = computed(() =>
  /sign in to confirm|login required|use --cookies|cookies for the authentication|需要登录|确认你不是机器人/i.test(
    errorDetail.value,
  ),
)

function localized(code: string): string {
  return te(`error.${code}`) ? t(`error.${code}`) : t(`error.unknown`)
}

/** Jump to the config page with the first broken row already open and in view. */
function goFix() {
  focusOn(invalid.value[0]?.key ?? null)
  emit('fixConfig')
}

function flashHint(text: string) {
  hint.value = text
  clearTimeout(hintTimer)
  hintTimer = setTimeout(() => (hint.value = ''), 4000)
}

async function fetchInfo() {
  await probe(url.value, cookiesEnabled.value)
}

/** Paste fills the box and probes in one go — that is the whole point of the button. */
function onPasted(pasted: string) {
  url.value = pasted
  void fetchInfo()
}

async function startDownload() {
  if (!media.value) return
  startError.value = null
  if (invalid.value.length > 0) {
    blocked.value = true
    return
  }
  blocked.value = false
  try {
    await start({
      url: url.value.trim(),
      title: media.value.title,
      useCookies: cookiesEnabled.value,
    })
    emit('started')
  } catch (err) {
    startError.value = localized(String(err).split('|')[0])
  }
}
</script>

<template>
  <section class="page">
    <header class="head">
      <h1>{{ t('nav.new') }}</h1>
    </header>

    <UrlBar
      v-model="url"
      :loading="loading"
      :disabled="toolMissing"
      @probe="fetchInfo"
      @pasted="onPasted"
      @paste-miss="flashHint(t('url.pasteMiss'))"
    />

    <div class="cookieRow">
      <label class="check">
        <input v-model="cookiesEnabled" type="checkbox" />
        <span>{{ t('cookies.use') }}</span>
      </label>
      <span v-if="cookiesEnabled" class="muted">
        {{ matchedCookie ? `${matchedCookie.domain}_cookies.txt` : t('cookies.noMatch') }}
      </span>
      <button class="ghost small" @click="cookiePanel = true">
        {{ t('cookies.manage') }}<em v-if="cookieFiles.length">({{ cookieFiles.length }})</em>
      </button>
    </div>

    <p v-if="errorText" class="error">{{ errorText }}</p>
    <pre v-if="errorText && errorDetail" class="detail">{{ errorDetail }}</pre>
    <p v-if="errorText && !errorDetail" class="hint">{{ t('error.detailHint') }}</p>
    <p v-if="needsCookie" class="hint">
      {{ t('cookies.needHint') }}
      <button class="linkish" @click="cookiePanel = true">{{ t('cookies.manage') }}</button>
    </p>
    <p v-if="hint" class="hint">{{ hint }}</p>

    <section v-if="media" class="card">
      <MediaCard :media="media" />
      <DownloadBar :disabled="toolMissing" :busy="starting" @start="startDownload" />
      <p v-if="blocked && invalid.length" class="error">
        {{ t('config.invalid.blocked', { n: invalid.length }) }}
        <button class="linkish" @click="goFix">{{ t('config.invalid.fix') }}</button>
      </p>
      <p v-if="startError" class="error">{{ startError }}</p>
      <p v-if="toolMissing" class="error">
        {{ t('tools.missingHint') }}
        <button class="linkish" @click="emit('fixConfig')">{{ t('nav.config') }}</button>
      </p>
    </section>
    <section v-else class="card empty">
      <p class="muted">{{ t('media.empty') }}</p>
    </section>

    <CookiePanel :open="cookiePanel" :domain-hint="hostOf(url)" @close="cookiePanel = false" />
  </section>
</template>

<style scoped>
.page { display: flex; flex-direction: column; gap: 14px; padding: 18px 20px; height: 100%; overflow: auto; }
.head { display: flex; align-items: center; justify-content: space-between; }
h1 { margin: 0; font-size: 16px; font-weight: 600; }
.card {
  background: var(--panel); border: 1px solid var(--line); border-radius: 10px;
  padding: 16px; display: flex; flex-direction: column; gap: 16px;
}
.card.empty { align-items: center; justify-content: center; min-height: 160px; }
.muted { color: var(--muted); margin: 0; }
.error { margin: 0; color: var(--bad); font-size: 13px; }
/* yt-dlp's own words, verbatim: the sentence above says what broke, this says why. */
.detail {
  margin: 0; padding: 8px 10px; max-height: 140px; overflow: auto;
  background: var(--bg); border: 1px solid var(--line); border-radius: 8px;
  color: var(--muted); font-size: 12px; line-height: 1.5;
  font-family: ui-monospace, Consolas, monospace; white-space: pre-wrap; word-break: break-word;
}
.hint { margin: 0; color: var(--muted); font-size: 12px; display: flex; align-items: center; gap: 8px; }
.cookieRow { display: flex; align-items: center; gap: 10px; font-size: 12px; }
.check { display: inline-flex; align-items: center; gap: 6px; cursor: pointer; }
.check input { cursor: pointer; accent-color: var(--accent); }
.cookieRow .muted { font-size: 12px; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
}
.ghost:hover { border-color: var(--accent); }
.ghost.small { padding: 2px 8px; }
.ghost em { font-style: normal; color: var(--muted); margin-left: 2px; }
.linkish {
  background: transparent; border: 0; color: var(--accent);
  cursor: pointer; font: inherit; font-size: 12px; padding: 0; text-decoration: underline;
}
</style>
