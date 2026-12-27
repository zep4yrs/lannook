<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { CheckCircle2, XCircle, Info, AlertCircle, X } from "lucide-vue-next";
import { useAppStore, type Toast } from "@/stores/app";
import { useLocale } from "@/i18n";
import type { ToastKind } from "@/types";

const app = useAppStore();
const { t } = useLocale();
const icons = { success: CheckCircle2, error: XCircle, info: Info, warning: AlertCircle };
const lifetimes: Record<ToastKind, number> = { success: 3200, info: 4200, warning: 5800, error: 0 };
const narrow = window.matchMedia("(max-width: 680px)");
const compact = ref(narrow.matches);
const hidden = ref(document.hidden);
const visible = computed(() => app.toasts.slice(compact.value ? -1 : -2));
const timers = new Map<number, number>();
const hovering = new Set<number>();
const focused = new Set<number>();

function stop(id: number) {
  window.clearTimeout(timers.get(id));
  timers.delete(id);
}
function arm(item: Toast) {
  const delay = item.duration ?? (item.action && item.kind !== "error" ? 6500 : lifetimes[item.kind]);
  if (!delay || hidden.value || hovering.has(item.id) || focused.has(item.id) || timers.has(item.id)) return;
  timers.set(item.id, window.setTimeout(() => {
    stop(item.id);
    app.dismissToast(item.id);
  },delay));
}
function pause(item: Toast, by: Set<number>, active: boolean) {
  if (active) {
    by.add(item.id);
    stop(item.id);
  } else {
    by.delete(item.id);
    arm(item);
  }
}
function revisit() { hidden.value = document.hidden; }
function resize() { compact.value = narrow.matches; }
function act(item: Toast) {
  app.dismissToast(item.id);
  item.action?.run();
}
watch([() => app.toasts.map(item => item.id), hidden], ([ids]) => {
  for (const id of [...timers.keys()]) if (hidden.value || !ids.includes(id)) stop(id);
  for (const set of [hovering, focused]) for (const id of set) if (!ids.includes(id)) set.delete(id);
  for (const item of app.toasts) arm(item);
}, { immediate: true });
onMounted(() => {
  document.addEventListener("visibilitychange", revisit);
  narrow.addEventListener("change", resize);
});
onBeforeUnmount(() => {
  document.removeEventListener("visibilitychange", revisit);
  narrow.removeEventListener("change", resize);
  for (const id of [...timers.keys()]) stop(id);
});
</script>

<template>
  <div class="toast-host" :class="{ arrival: visible.some(item => item.key === 'incoming') }" aria-live="polite" aria-relevant="additions text">
    <TransitionGroup name="toast">
      <div v-for="item in visible" :key="item.id" class="toast-item" role="status" aria-atomic="true"
        :data-kind="item.kind"
        @mouseenter="pause(item, hovering, true)" @mouseleave="pause(item, hovering, false)"
        @focusin="pause(item, focused, true)" @focusout="pause(item, focused, false)">
        <component :is="icons[item.kind]" class="status-icon" :size="18" :stroke-width="2.1" aria-hidden="true"/>
        <div class="message">
          <strong>{{item.title}}</strong>
          <span v-if="item.description">{{item.description}}</span>
        </div>
        <button v-if="item.action" class="toast-action" type="button" @click="act(item)">{{item.action.label}}</button>
        <button type="button" class="toast-close" :aria-label="t('common.close')" @click="app.dismissToast(item.id)"><X :size="15"/></button>
      </div>
    </TransitionGroup>
  </div>
</template>

<style scoped>
.toast-host {
  position:fixed;bottom:22px;right:22px;z-index:var(--z-toast);display:flex;align-items:flex-end;
  flex-direction:column;gap:9px;pointer-events:none;max-width:calc(100vw - 28px);
}
.toast-item {
  pointer-events:auto;display:flex;align-items:center;gap:10px;width:fit-content;
  max-width:min(411px,100%);min-width:min(256px,100%);padding:9px 8px 9px 15px;
  background:var(--color-surface-elevated);border:1px solid var(--color-border);
  border-radius:var(--radius-lg);box-shadow:var(--shadow-lg);box-sizing:border-box;
}
.status-icon,.toast-action,.toast-close {flex:none;}
.status-icon {color:var(--color-state-info);}
[data-kind=success] .status-icon {color:var(--color-state-success);}
[data-kind=warning] .status-icon {color:var(--color-state-warning);}
[data-kind=error] .status-icon {color:var(--color-state-error);}
.message {min-width:0;flex:1;overflow-wrap:anywhere;line-height:1.45;}
.message strong {display:block;color:var(--color-text-primary);font-size:var(--text-sm);font-weight:var(--weight-medium);}
.message span {display:block;color:var(--color-text-secondary);font-size:var(--text-xs);margin-top:2px;overflow:auto;max-height:6em;}
button {display:grid;place-items:center;background:none;border:0;border-radius:var(--radius-md);cursor:pointer;min-height:32px;}
button:hover {background:var(--color-hover);}
.toast-action {font-weight:var(--weight-semibold);color:var(--color-text-brand);font-size:var(--text-sm);padding:4px 8px;}
.toast-action:hover {background:var(--color-brand-primary-soft);}
.toast-close {color:var(--color-text-secondary);width:32px;margin-left:-5px;}
.toast-item:focus-within {border-color:var(--color-ring);}
@media(prefers-reduced-motion:no-preference) {
  .toast-enter-active,.toast-move {transition:transform .23s cubic-bezier(.17,.84,.27,1),opacity .18s ease;}
  .toast-leave-active {transition:opacity .12s ease;position:absolute;bottom:0;right:0;pointer-events:none;}
  .toast-enter-from {transform:translateY(var(--rise,9px));opacity:0;}
  .toast-leave-to {opacity:0;}
}
@media(max-width:680px) {
  .toast-host {--rise:-6px;inset:calc(61px + env(safe-area-inset-top)) 12px auto;max-width:none;align-items:center;}
  /* A pending request already has a permanent action below the header. */
  .toast-host.arrival {--rise:6px;inset:auto 12px calc(76px + env(safe-area-inset-bottom));}
  .toast-item {gap:6px;padding:5px 5px 5px 12px;width:100%;max-width:420px;}
  button {min-height:40px;}
  .toast-action {padding-inline:6px;}
  .toast-close {width:36px;margin-left:0;}
}
</style>
