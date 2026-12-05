<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import type { MediaInfo } from '../types'
import { formatDuration } from '../lib/format'

defineProps<{ media: MediaInfo }>()

const { t } = useI18n()
</script>

<template>
  <section class="card">
    <img v-if="media.thumbnail" class="thumb" :src="media.thumbnail" alt="" referrerpolicy="no-referrer" />
    <div class="meta">
      <h2 :title="media.title">{{ media.title }}</h2>
      <dl>
        <template v-if="media.uploader">
          <dt>{{ t('media.uploader') }}</dt>
          <dd>{{ media.uploader }}</dd>
        </template>
        <template v-if="formatDuration(media.duration)">
          <dt>{{ t('media.duration') }}</dt>
          <dd>{{ formatDuration(media.duration) }}</dd>
        </template>
      </dl>
    </div>
  </section>
</template>

<style scoped>
.card { display: flex; gap: 14px; align-items: flex-start; }
.thumb { width: 168px; border-radius: 8px; border: 1px solid var(--line); flex: none; }
.meta { min-width: 0; }
h2 {
  margin: 0 0 6px; font-size: 15px; font-weight: 600; line-height: 1.35;
  overflow: hidden; text-overflow: ellipsis; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical;
}
dl { display: flex; gap: 14px; margin: 0; font-size: 12px; }
dt { color: var(--muted); }
dd { margin: 0 0 0 4px; }
</style>
