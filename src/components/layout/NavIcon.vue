<script setup lang="ts">
/** Stroke-only 16px glyphs, inlined: the bundled CJK fonts carry no pictographs, so an emoji or an
 *  icon-font glyph would render as a tofu box on the very platforms this app targets. */
defineProps<{ name: 'plus' | 'list' | 'play' | 'check' | 'alert' | 'gear' | 'doc' }>()
</script>

<template>
  <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <template v-if="name === 'plus'">
      <path d="M8 3.5v9M3.5 8h9" />
    </template>
    <template v-else-if="name === 'list'">
      <path d="M3 4.5h10M3 8h10M3 11.5h10" />
    </template>
    <template v-else-if="name === 'play'">
      <path d="M5.5 3.6 12 8l-6.5 4.4z" />
    </template>
    <template v-else-if="name === 'check'">
      <path d="M3.2 8.4 6.6 11.8 12.8 4.6" />
    </template>
    <template v-else-if="name === 'alert'">
      <circle cx="8" cy="8" r="5.6" />
      <path d="M8 5.2v3.4M8 10.9v.1" />
    </template>
    <template v-else-if="name === 'gear'">
      <circle cx="8" cy="8" r="2.3" />
      <path d="M8 2.4v1.8M8 11.8v1.8M2.4 8h1.8M11.8 8h1.8M4.1 4.1l1.3 1.3M10.6 10.6l1.3 1.3M11.9 4.1l-1.3 1.3M5.4 10.6l-1.3 1.3" />
    </template>
    <template v-else>
      <path d="M4.4 2.4h4.2l3 3v8.2H4.4z" />
      <path d="M8.4 2.6v3h3" />
    </template>
  </svg>
</template>

<style scoped>
svg { width: 16px; height: 16px; flex: none; }
</style>
