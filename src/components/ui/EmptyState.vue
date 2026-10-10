<script setup lang="ts">
import { computed } from "vue";
import Skeleton from "./Skeleton.vue";

/**
 * Empty-state primitive (Silk M1): icon + title + description + optional
 * action, so "no data" screens stop being one-off divs.
 *
 * With `loading` it becomes the skeleton twin of that state: a text-less
 * placeholder that avoids flashing copy which is about to be replaced.
 * `lines` (1-3) tunes the placeholder height for the caller's list.
 */
const props = withDefaults(
  defineProps<{
    title?: string;
    description?: string;
    loading?: boolean;
    lines?: number;
  }>(),
  { loading: false, lines: 2 }
);

const skeletonLines = computed(() => Math.max(1, Math.min(3, props.lines)));
</script>

<template>
  <div v-if="loading" class="empty-state empty-state--loading" aria-busy="true">
    <span class="empty-state__spinner" aria-hidden="true" />
    <div class="empty-state__lines" aria-hidden="true">
      <Skeleton
        v-for="line in skeletonLines"
        :key="line"
        width="100%"
        height="10px"
        class="empty-state__line"
      />
    </div>
    <p class="empty-state__sr">{{ title ?? "" }}</p>
  </div>
  <div v-else class="empty-state">
    <div v-if="$slots.icon" class="empty-state__icon" aria-hidden="true">
      <slot name="icon" />
    </div>
    <p class="empty-state__title">{{ title }}</p>
    <p v-if="description" class="empty-state__desc">{{ description }}</p>
    <div v-if="$slots.action" class="empty-state__action">
      <slot name="action" />
    </div>
  </div>
</template>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 28px 16px;
  border: 1px dashed var(--color-border-strong);
  border-radius: var(--radius-md);
  text-align: center;
  /* Anchors the visually-hidden loading label. */
  position: relative;
}
.empty-state__icon {
  display: grid;
  place-items: center;
  color: var(--color-text-tertiary);
}
.empty-state__title {
  margin: 4px 0 0;
  font-size: var(--text-base);
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
}
.empty-state__desc {
  margin: 0;
  max-width: 380px;
  color: var(--color-text-tertiary);
  font-size: var(--text-sm);
  line-height: 1.5;
}
.empty-state__action { margin-top: 10px; }

.empty-state--loading { gap: 12px; }
.empty-state__spinner {
  width: 18px;
  height: 18px;
  border: 2px solid var(--color-border-strong);
  border-top-color: var(--color-brand-primary);
  border-radius: var(--radius-full);
  animation: empty-state-spin 720ms linear infinite;
}
.empty-state__lines {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: min(280px, 100%);
}
.empty-state__line:nth-child(2) { width: 72%; }
.empty-state__line:nth-child(3) { width: 48%; }
/* Only for assistive tech: screen readers still hear which view is loading. */
.empty-state__sr {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

@keyframes empty-state-spin { to { transform: rotate(360deg); } }

@media (prefers-reduced-motion: reduce) {
  .empty-state__spinner { animation-duration: 1.8s; }
}
</style>
