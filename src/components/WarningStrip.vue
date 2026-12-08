<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'

const props = defineProps<{ warnings: string[] }>()
const emit = defineEmits<{ reimport: []; dropCookie: [] }>()

const { t } = useI18n()
const expanded = ref(false)

/** yt-dlp's own phrasing for "the session this cookie file describes is over". */
const COOKIE = /cookies? (?:for the authentication |provided .* )?(?:are |is )?no longer valid|cookies for the authentication|sign in to confirm|--cookies/i

const cookieWarning = computed(() => props.warnings.find((line) => COOKIE.test(line)) ?? null)
const otherWarnings = computed(() =>
  props.warnings.filter((line) => !COOKIE.test(line) && line !== cookieWarning.value),
)

const headline = computed(() => {
  if (cookieWarning.value) return t('warn.cookieTitle')
  return t('warn.many', { n: props.warnings.length })
})

const firstLine = computed(() => cookieWarning.value ?? props.warnings[0] ?? '')
const rest = computed(() => (cookieWarning.value ? otherWarnings.value : props.warnings.slice(1)))
</script>

<template>
  <section class="strip" :class="{ cookie: !!cookieWarning }">
    <div class="body">
      <p class="head">{{ headline }}</p>
      <pre class="raw">{{ firstLine }}</pre>
      <template v-if="expanded">
        <pre v-for="line in rest" :key="line" class="raw">{{ line }}</pre>
      </template>
      <button v-if="rest.length && !expanded" class="linkish" @click="expanded = true">
        {{ t('warn.more', { n: rest.length }) }}
      </button>
    </div>
    <div v-if="cookieWarning" class="actions">
      <button class="ghost small" @click="emit('reimport')">{{ t('warn.reimport') }}</button>
      <button class="ghost small" @click="emit('dropCookie')">{{ t('warn.dropCookie') }}</button>
    </div>
  </section>
</template>

<style scoped>
.strip {
  display: flex; gap: 12px; align-items: flex-start;
  border-radius: 10px; padding: 10px 12px; font-size: 12px;
  border: 1px solid var(--line); background: var(--panel);
}
.strip.cookie {
  border-color: color-mix(in srgb, var(--warn, #b8860b) 45%, var(--line));
  background: color-mix(in srgb, var(--warn, #b8860b) 9%, var(--panel));
}
.body { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.head { margin: 0; font-weight: 600; }
/* yt-dlp's own words: verbatim, and small enough to keep the strip from dominating the page. */
.raw {
  margin: 0; padding: 0; background: none; border: 0;
  color: var(--muted); font-size: 11.5px; line-height: 1.45;
  font-family: ui-monospace, Consolas, monospace; white-space: pre-wrap; word-break: break-word;
}
.actions { display: flex; gap: 8px; flex: none; }
.ghost {
  background: transparent; color: var(--text); border: 1px solid var(--line);
  border-radius: 6px; cursor: pointer; font-size: 12px;
}
.ghost.small { padding: 2px 8px; }
.ghost:hover { border-color: var(--accent); }
.linkish {
  background: transparent; border: 0; color: var(--accent);
  cursor: pointer; font: inherit; font-size: 12px; padding: 0; text-align: left; text-decoration: underline;
}
</style>
