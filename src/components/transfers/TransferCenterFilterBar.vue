<script setup lang="ts">
import { computed } from "vue";
import { useLocale } from "@/i18n";
export type TransferCenterFilter = "all" | "active" | "completed" | "attention";

interface Props {
  modelValue: TransferCenterFilter;
  counts: Record<TransferCenterFilter, number>;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  "update:modelValue": [value: TransferCenterFilter];
}>();
const { t } = useLocale();

const filters = computed<{ value: TransferCenterFilter; label: string }[]>(() => [
  { value: "all", label: t("transfers.filter.all") },
  { value: "active", label: t("transfers.filter.active") },
  { value: "completed", label: t("transfers.filter.completed") },
  { value: "attention", label: t("transfers.filter.attention") },
]);
</script>

<template>
  <nav class="filter-bar" :aria-label="t('transfers.filter')">
    <button
      v-for="filter in filters"
      :key="filter.value"
      class="filter-button"
      :class="{ 'filter-button--active': props.modelValue === filter.value }"
      :aria-pressed="props.modelValue === filter.value"
      type="button"
      @click="emit('update:modelValue', filter.value)"
    >
      <span>{{ filter.label }}</span>
      <span class="filter-count">{{ props.counts[filter.value] }}</span>
    </button>
  </nav>
</template>

<style scoped>
.filter-bar {display:flex;gap:19px;flex-wrap:wrap;align-items:center;}
.filter-button {display:flex;align-items:center;gap:7px;cursor:pointer;border:0;background:transparent;border-radius:0;
  position:relative;padding:7px 0 13px;font-size:var(--text-base);color:var(--color-text-secondary);}
.filter-button::after {content:"";position:absolute;left:0;right:0;bottom:0;height:2px;transform:scaleX(0);
  border-radius:var(--radius-full);background:currentColor;}
.filter-button:hover,.filter-button--active {color:var(--color-text-brand);}
.filter-button--active {font-weight:var(--weight-semibold);}
.filter-button--active::after {transform:scaleX(1);}
.filter-count {font-size:var(--text-xs);border-radius:var(--radius-sm);background:var(--color-surface-inset);
  padding:1px 6px;min-width:19px;font-variant-numeric:tabular-nums;}
.filter-button--active .filter-count {background:var(--color-brand-primary-soft);}
@media(prefers-reduced-motion:no-preference){.filter-button::after {transition:transform var(--transition-spring);}}
@container workspace (max-width:850px){.filter-bar{gap:14px;}.filter-button {font-size:var(--text-sm);gap:5px;}}
</style>
