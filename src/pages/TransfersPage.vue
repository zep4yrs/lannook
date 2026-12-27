<script setup lang="ts">
import { requiresAttention, retryableTask, isActiveTask, isOutgoingInvitation } from "@/utils/transferState";
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  FolderOpen, Pause, Play, X, ChevronRight, Search, Trash2, RotateCcw, ArrowRight, Clock3,
  ListChecks, Check, CircleAlert, CheckCircle2, FileSearch, Network, Copy,
} from "lucide-vue-next";
import AppButton from "@/components/ui/AppButton.vue";
import FileMark from "@/components/common/FileMark.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
import { useTransfersStore } from "@/stores/transfers";
import { useDevicesStore } from "@/stores/devices";
import { useSettingsStore } from "@/stores/settings";
import { useAppStore } from "@/stores/app";
import { isTauri, openReceiveFolder } from "@/services/tauri";
import type { TransferTask } from "@/types";
import TransferCenterFilterBar, { type TransferCenterFilter } from "@/components/transfers/TransferCenterFilterBar.vue";
import ConfirmDialog from "@/components/common/ConfirmDialog.vue";
import { formatBytes, formatSpeed, formatRemaining, formatRelativeTime } from "@/utils/format";
import { useLocale } from "@/i18n";
import { celebrateRow, useListEnter } from "@/utils/motion";
import Skeleton from "@/components/ui/Skeleton.vue";

const transfersStore = useTransfersStore();
const devicesStore = useDevicesStore();
const settingsStore = useSettingsStore();
const appStore = useAppStore();
const route = useRoute();
const router = useRouter();
const { t } = useLocale();

const expandedId = shallowRef<string | null>(typeof route.query.task === "string" ? route.query.task : null);
watch(() => route.query.task, id => {
  if (typeof id === "string") {
    expandedId.value = id;
    if (!filteredTransfers.value.some(task=>task.id===id)) searchQuery.value = "";
  }
});
const now = shallowRef(Date.now());
const searchQuery = ref("");
const showSelection = ref(false);
const selectedIds = ref<string[]>([]);
let elapsedTimer: ReturnType<typeof window.setInterval> | null = null;

const retryableSelection = computed(() => transfersStore.transfers.filter(
  task => selectedIds.value.includes(task.id) && !task.dispatchId && retryableTask(task)
));

function parseFilter(value: unknown): TransferCenterFilter {
  if (value === "active" || value === "completed" || value === "attention") {
    return value;
  }
  return "all";
}

const selectedFilter = computed(() => parseFilter(route.query.filter));

function matchesSearch(task: TransferTask): boolean {
  const query = searchQuery.value.trim().toLowerCase();
  if (!query) return true;
  return (
    task.files.some((file) => file.name.toLowerCase().includes(query)) ||
    getDeviceName(task.sourceDeviceId).toLowerCase().includes(query) ||
    getDeviceName(task.targetDeviceId).toLowerCase().includes(query)
  );
}

const filteredTransfers = computed(() => {
  const base = (() => {
    switch (selectedFilter.value) {
      case "active":
        return transfersStore.activeTransfers;
      case "completed":
        return transfersStore.completedTransfers;
      case "attention":
        return transfersStore.transfers.filter((task) => requiresAttention(task));
      default:
        return transfersStore.transfers;
    }
  })();
  return base.filter(matchesSearch);
});

const filterCounts = computed<Record<TransferCenterFilter, number>>(() => ({
  all: transfersStore.transfers.length,
  active: transfersStore.activeTransfers.length,
  completed: transfersStore.completedTransfers.length,
  attention: transfersStore.transfers.filter((task) => requiresAttention(task)).length,
}));

const emptyStateText = computed(() => {
  const labels: Record<TransferCenterFilter, string> = {
    all: t("transfers.empty.all"),
    active: t("transfers.empty.active"),
    completed: t("transfers.empty.completed"),
    attention: t("transfers.empty.attention"),
  };
  return labels[selectedFilter.value];
});

const activeCount = computed(
  () => transfersStore.activeTransfers.length
);

const totalSpeed = computed(() => {
  const total = transfersStore.transfers.reduce(
    (sum, t) => sum + t.speedBytesPerSecond,
    0
  );
  return formatSpeed(total);
});

function parseTimestamp(value: string | undefined): number | null {
  if (!value) return null;
  const parsed = Date.parse(value);
  if (!Number.isNaN(parsed)) return parsed;
  const seconds = Number(value);
  return Number.isFinite(seconds) ? seconds * 1_000 : null;
}

function formatElapsed(task: TransferTask): string {
  const start = parseTimestamp(task.createdAt);
  const end = task.completedAt ? parseTimestamp(task.completedAt) : now.value;
  if (!start || !end || end < start) return "—";
  const elapsed = Math.floor((end - start) / 1_000);
  const minutes = Math.floor(elapsed / 60);
  const seconds = elapsed % 60;
  return minutes > 0 ? `${minutes}m ${seconds}s` : `${seconds}s`;
}

function getDeviceName(id: string): string {
  if (id === "local") return t("flight.host");
  const device = devicesStore.devices.find((d) => d.id === id);
  return device?.name ?? id;
}

function getRelayPath(task: TransferTask): string | null {
  if (task.direction !== "relay") return null;
  const source = getDeviceName(task.sourceDeviceId);
  const target = getDeviceName(task.targetDeviceId);
  return `${source} → ${t("transfers.host")} → ${target}`;
}

function getStatusLabel(status: string): string {
  const map: Record<string, string> = {
    transferring: t("transfer.status.transferring"),
    verifying: t("transfer.status.verifying"),
    paused: t("transfer.status.paused"),
    completed: t("transfer.status.completed"),
    waiting: t("transfer.status.waiting"),
    requesting: t("transfer.status.requesting"),
    awaiting_acceptance: t("transfer.status.awaitingAcceptance"),
    accepted: t("transfer.status.accepted"),
    rejected: t("transfer.status.rejected"),
    expired: t("transfer.status.expired"),
    cancelled: t("transfer.status.cancelled"),
    failed: t("transfer.status.failed"),
  };
  return map[status] ?? status;
}

function getStatusClass(status: string): string {
  if (status === "transferring") return "badge--success";
  if (status === "verifying") return "badge--warning";
  if (status === "paused") return "badge--neutral";
  if (status === "completed") return "badge--success";
  if (status === "awaiting_acceptance") return "badge--warning";
  if (status === "accepted") return "badge--success";
  if (status === "rejected" || status === "cancelled" || status === "failed") return "badge--error";
  if (status === "expired") return "badge--neutral";
  return "badge--neutral";
}

function getShortChecksum(checksum: string): string {
  const normalized = checksum.replace(/\s/g, "").toUpperCase();
  if (normalized.length <= 16) return normalized;
  return `${normalized.slice(0, 8)} · ${normalized.slice(-8)}`;
}

const current = computed(() => filteredTransfers.value.find(task => task.id === expandedId.value)
  ?? filteredTransfers.value.find(task => requiresAttention(task)) ?? filteredTransfers.value[0]);
const detailsRef = ref<HTMLDivElement | null>(null);
const actionId = ref("");
const canDelete = computed(() => selectedIds.value.length > 0 && selectedIds.value.every(id => {
  const task = transfersStore.transfers.find(item => item.id===id);
  return task && !isActiveTask(task);
}));
const canPause = (task: TransferTask) => task.direction !== "download_from_host" &&
  task.relayStage !== "downloading_to_target" && ["paused","transferring"].includes(task.status);
const withBar = (task: TransferTask) => ["transferring","verifying","paused"].includes(task.status);
const percent = (task: TransferTask) => Math.max(0,Math.min(100,Math.round(
  (task.status==="verifying" ? task.checksumProgress ?? 0 : task.progress) * 100
)));
function deviceProps(id: string) {
  const peer = devicesStore.devices.find(d=>d.id===id);
  return id==="local" ? {type:"desktop"} : {type:peer?.deviceType ?? "browser",platform:peer?.platform};
}
function localTime(iso: string) {
  return new Date(iso).toLocaleString(document.documentElement.lang || undefined,{month:"short",day:"numeric",hour:"2-digit",minute:"2-digit",second:"2-digit"});
}
async function copyChecksum(value: string) {
  try {await navigator.clipboard.writeText(value);appStore.pushToast("success",t("desk.copied"));}
  catch {appStore.pushToast("warning",t("desk.copyFailed"));}
}
async function selectTask(task: TransferTask) {
  if (showSelection.value) { toggleSelect(task.id);return; }
  expandedId.value=task.id;
  await router.replace({name:"transfers",query:{...route.query,task:task.id}});
  if (window.innerWidth < 780) {
    await nextTick();
    detailsRef.value?.closest("aside")?.scrollIntoView({block:"start"});
  }
}
watch(searchQuery,()=>{ if(showSelection.value) selectedIds.value=[]; });

function selectFilter(filter: TransferCenterFilter) {
  if (filter === selectedFilter.value) return;
  expandedId.value = null;
  exitSelection();
  void router.replace({
    name: "transfers",
    query: filter === "all" ? {} : { filter },
  });
}

// audit-10/11: destructive actions require explicit confirmation.
const cancelTarget = shallowRef<TransferTask | null>(null);
const batchDeleteVisible = ref(false);

function requestCancel(task: TransferTask) {
  cancelTarget.value = task;
}

function confirmCancel() {
  const task = cancelTarget.value;
  cancelTarget.value = null;
  if (task) transfersStore.cancelTransfer(task.id);
}

async function handlePause(task: TransferTask) {
  if (actionId.value || !canPause(task)) return;
  actionId.value=task.id;
  try {
    if (task.status==="paused") await transfersStore.resumeTransfer(task.id);
    else await transfersStore.pauseTransfer(task.id);
  } finally {actionId.value="";}
}

async function handleOpenReceiveFolder() {
  if (!isTauri()) {
    appStore.pushToast("info", t("transfers.desktopOnly"), t("transfers.desktopOnlyDescription"));
    return;
  }
  try {
    await openReceiveFolder();
  } catch (err) {
    console.error("[transfers] Failed to open receive folder:", err);
    appStore.pushToast("error", t("transfers.openFailed"), t("transfers.openFailedDescription"));
  }
}

function handleRetry(id: string) {
  transfersStore.retryTransfer(id);
}

function toggleSelect(id: string) {
  if (selectedIds.value.includes(id)) {
    selectedIds.value = selectedIds.value.filter((selected) => selected !== id);
  } else {
    selectedIds.value.push(id);
  }
}

const allSelected = computed(() => {
  const visible = filteredTransfers.value;
  return visible.length > 0 && visible.every((task) => selectedIds.value.includes(task.id));
});

function toggleSelectAll() {
  if (allSelected.value) {
    const visibleIds = new Set(filteredTransfers.value.map((task) => task.id));
    selectedIds.value = selectedIds.value.filter((id) => !visibleIds.has(id));
  } else {
    for (const task of filteredTransfers.value) {
      if (!selectedIds.value.includes(task.id)) selectedIds.value.push(task.id);
    }
  }
}

function exitSelection() {
  showSelection.value = false;
  selectedIds.value = [];
}

async function batchRetry() {
  const retry = [...retryableSelection.value];
  if (!retry.length) return;
  for (const task of retry) await transfersStore.retryTransfer(task.id);
  exitSelection();
}

async function batchDelete() {
  if (!canDelete.value) return;
  // audit-11: confirm before wiping history records.
  batchDeleteVisible.value = true;
}

async function confirmBatchDelete() {
  if (!canDelete.value) { batchDeleteVisible.value = false; return; }
  const ids = [...selectedIds.value];
  batchDeleteVisible.value = false;
  exitSelection();
  await transfersStore.removeTransfers(ids);
}

// audit-35: only tick the clock while transfers are actually active; idle
// history pages no longer re-render every second.
onMounted(() => {
  window.addEventListener("keydown", onGlobalKeydown);
  void transfersStore.fetchTransfers();
  // Only register listeners once
  if (!transfersStore.listenersRegistered) {
    transfersStore.setupWebSocketListeners();
  }
});

watch(
  activeCount,
  (count) => {
    if (count > 0 && elapsedTimer === null) {
      elapsedTimer = window.setInterval(() => {
        now.value = Date.now();
      }, 1_000);
    } else if (count === 0 && elapsedTimer !== null) {
      window.clearInterval(elapsedTimer);
      elapsedTimer = null;
    }
  },
  { immediate: true }
);

onUnmounted(() => {
  if (elapsedTimer !== null) window.clearInterval(elapsedTimer);
  window.removeEventListener("keydown", onGlobalKeydown);
});

// audit-26 (partial): "/" jumps to search from anywhere on the page,
// unless the user is already typing in a field.
const searchInputRef = ref<HTMLInputElement | null>(null);

function onGlobalKeydown(event: KeyboardEvent) {
  if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey) return;
  const target = event.target as HTMLElement | null;
  const typing =
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target?.isContentEditable;
  if (typing || document.querySelector('[role="dialog"]')) return;
  event.preventDefault();
  searchInputRef.value?.focus();
}

// ── List choreography: stagger rows in when the visible set changes ──
const tableBodyRef = ref<HTMLElement | null>(null);
useListEnter(
  () => filteredTransfers.value.map((task) => task.id).join(","),
  () => tableBodyRef.value?.querySelectorAll(".transfer-row:not(.transfer-row--skeleton)")
);

// ── Celebration: accent wash + micro-lift when a transfer completes ──
watch(
  () => transfersStore.transfers.map((task) => [task.id, task.status] as const),
  (rows, previous) => {
    const prevMap = new Map(previous ?? []);
    for (const [id, status] of rows) {
      if (status === "completed" && prevMap.has(id) && prevMap.get(id) !== "completed") {
        void nextTick(() => {
          celebrateRow(document.querySelector(`[data-tid="${id}"]`));
        });
      }
    }
  },
  { deep: false }
);
</script>

<template>
  <div class="ln-page transfers-page">
    <header class="ln-top">
      <div>
        <h1>{{ t('transfers.title') }}</h1>
        <p>{{ activeCount && transfersStore.transfers.some(row=>row.speedBytesPerSecond>0)
          ? t('transfers.summary',{count:activeCount,speed:totalSpeed}) : t('desk.trueTransfer') }}</p>
      </div>
      <AppButton variant="secondary" @click="handleOpenReceiveFolder"><FolderOpen :size="16"/>{{ t('received.openFolder') }}</AppButton>
    </header>
    <div class="ln-board">
      <section class="ln-panel transfer-browser">
        <div class="browser-head">
          <TransferCenterFilterBar :model-value="selectedFilter" :counts="filterCounts" @update:model-value="selectFilter" />
          <div class="ln-row browser-tools">
            <label class="ln-search ln-grow">
              <Search :size="15"/>
              <input ref="searchInputRef" v-model="searchQuery" type="text" :aria-label="t('transfers.searchPlaceholder')"
                :placeholder="t('transfers.searchPlaceholder')"/>
              <button v-if="searchQuery" type="button" :aria-label="t('desk.searchReset')" @click="searchQuery=''"><X :size="14"/></button>
              <kbd v-else>/</kbd>
            </label>
            <AppButton variant="secondary" @click="showSelection ? exitSelection() : showSelection=true">
              <ListChecks :size="16"/>{{t(showSelection?'transfers.cancelSelect':'transfers.select')}}
            </AppButton>
          </div>
          <div v-if="showSelection" class="batch-bar ln-row">
            <label class="ln-row"><input type="checkbox" :checked="allSelected" @change="toggleSelectAll"
              :aria-label="t('desk.allSelected')" />{{selectedIds.length}}</label>
            <span class="ln-sub ln-grow">{{t('desk.selectionHint')}}</span>
            <AppButton size="sm" variant="secondary" :disabled="!retryableSelection.length" @click="batchRetry">
              <RotateCcw :size="14"/>{{t('transfers.batchRetry')}}
            </AppButton>
            <AppButton size="sm" variant="ghost" :disabled="!canDelete" @click="batchDelete">
              <Trash2 :size="14"/>{{t('transfers.batchDelete')}}
            </AppButton>
          </div>
        </div>
        <div v-if="transfersStore.isLoading" class="loading" aria-busy="true">
          <Skeleton v-for="i in 3" :key="i" width="100%" height="62px"/>
        </div>
        <div v-else-if="!filteredTransfers.length" class="ln-empty">
          <div class="empty-trace"><DeviceArt type="desktop"/><i/><ArrowRight :size="15"/><i/><DeviceArt type="browser"/></div>
          <h2>{{searchQuery?t('desk.searchNone'):emptyStateText}}</h2>
          <p class="ln-sub">{{t("transfers.emptyHint")}}</p>
          <AppButton v-if="searchQuery" size="sm" variant="secondary" @click="searchQuery=''">{{t("desk.searchReset")}}</AppButton>
          <RouterLink v-else class="ln-link" :to="{name:'home'}">{{t('home.title')}}<ArrowRight :size="14"/></RouterLink>
        </div>
        <div v-else ref="tableBodyRef" class="table-body">
          <article v-for="task in filteredTransfers" :key="task.id" :data-tid="task.id"
            class="transfer-row" :class="{current:current?.id===task.id}">
            <input v-if="showSelection" type="checkbox" :aria-label="t('transfers.select')+' '+task.files[0]?.name"
              :checked="selectedIds.includes(task.id)" @change="toggleSelect(task.id)"/>
            <button class="task-target" type="button" :aria-label="t('desk.details',{name:task.files[0]?.name ?? t('home.fileName')})"
              :aria-pressed="current?.id===task.id" @click="selectTask(task)">
              <FileMark :name="task.files[0]?.name || ''"/>
              <span class="task-body">
                <span class="task-heading">
                  <strong class="ln-trunc" :title="task.files[0]?.name">{{task.files[0]?.name || t('received.unnamed')}}</strong>
                  <small v-if="task.files.length>1" class="ln-pill">+{{task.files.length-1}}</small>
                </span>
                <span class="task-meta ln-sub">
                  <span class="ln-trunc">{{ getDeviceName(task.sourceDeviceId) }}</span>
                  <ArrowRight :size="12"/><span class="ln-trunc">{{getDeviceName(task.targetDeviceId)}}</span>
                  <span class="ln-nowrap">· {{formatBytes(task.totalBytes)}}</span>
                </span>
                <span class="meter" v-if="withBar(task)"><i :style="{width:percent(task)+'%'}"/></span>
              </span>
              <span class="task-tail">
                <span class="task-state" :class="getStatusClass(task.status)">
                  <CheckCircle2 v-if="task.status==='completed'" :size="14"/>
                  <CircleAlert v-else-if="['failed','rejected','expired'].includes(task.status)" :size="14"/>
                  <Clock3 v-else-if="!withBar(task)" :size="14"/>
                  {{ getStatusLabel(task.status) }} <template v-if="withBar(task)">{{percent(task)}}%</template>
                </span>
                <small>{{ task.speedBytesPerSecond>0 ? formatSpeed(task.speedBytesPerSecond) : formatRelativeTime(task.completedAt ?? task.createdAt) }}</small>
              </span>
            </button>
            <button v-if="canPause(task)" class="ln-icon-btn" type="button" :disabled="actionId===task.id"
              :aria-label="t(task.status==='paused'?'transfers.resume':'transfers.pause')" :title="t(task.status==='paused'?'transfers.resume':'transfers.pause')"
              @click="handlePause(task)">
              <Play v-if="task.status==='paused'" :size="16"/><Pause v-else :size="16"/>
            </button>
            <ChevronRight v-else :size="15" class="ln-quiet"/>
          </article>
        </div>
      </section>

      <aside class="ln-panel ln-rail" :aria-label="t('desk.transferDetails')">
        <Transition name="ln-slide" mode="out-in">
          <div v-if="current" :key="current.id" ref="detailsRef" class="transfer-detail">
            <div class="ln-row side-title">
              <h2 class="ln-title ln-grow">{{t("desk.transferDetails")}}</h2>
              <span class="ln-pill" :class="current.status==='completed'?'good':'info'">{{ getStatusLabel(current.status) }}</span>
            </div>
            <div class="ln-figure journey">
              <div class="pair-icons">
                <DeviceArt v-bind="deviceProps(current.sourceDeviceId)"/>
                <div class="journey-line" :class="{moving:current.status==='transferring',done:current.status==='completed'}">
                  <span v-if="current.direction==='relay'" class="relay"><Laptop :size="15"/></span>
                  <span v-else-if="current.status==='completed'" class="ok"><Check :size="13" :stroke-width="3"/></span>
                  <ArrowRight v-else :size="15"/>
                </div>
                <DeviceArt v-bind="deviceProps(current.targetDeviceId)"/>
              </div>
              <div class="pair-names">
                <span>{{getDeviceName(current.sourceDeviceId)}}</span>
                <span>{{getDeviceName(current.targetDeviceId)}}</span>
              </div>
              <p v-if="current.direction==='relay'" class="ln-sub">{{getRelayPath(current)}}</p>
            </div>
            <div class="detail-content">
              <div class="ln-row"><strong class="ln-grow">{{t('flight.filesIn',{count:current.files.length})}}</strong>
                <span class="ln-numeric">{{formatBytes(current.totalBytes)}}</span>
              </div>
              <div class="manifest">
                <div class="manifest-item" v-for="file in current.files" :key="file.id">
                  <div class="ln-mini-file">
                    <FileMark :name="file.name"/><div class="ln-grow">
                      <span class="ln-trunc" :title="file.name">{{file.name}}</span>
                      <small>{{formatBytes(file.size)}}</small>
                    </div>
                  </div>
                  <details v-if="file.checksum">
                    <summary>SHA-256 · {{getShortChecksum(file.checksum)}}</summary>
                    <code>{{file.checksum}}</code>
                    <button class="ln-link" @click="copyChecksum(file.checksum)"><Copy :size="13"/>{{t('desk.copyDigest')}}</button>
                  </details>
                </div>
              </div>
              <template v-if="withBar(current)">
                <div class="ln-row ln-sub"><span class="ln-grow">{{ formatBytes(current.transferredBytes) }} / {{ formatBytes(current.totalBytes) }}</span>
                  <strong>{{percent(current)}}%</strong></div>
                <div class="meter detail-progress" role="progressbar" :aria-label="t('transfers.progress')" :aria-valuenow="percent(current)" aria-valuemin="0" aria-valuemax="100"><i :style="{width:percent(current)+'%'}"/></div>
              </template>
              <dl class="ln-facts">
                <div><dt>{{t('transfers.startedAt')}}</dt><dd>{{localTime(current.createdAt)}}</dd></div>
                <div v-if="current.completedAt"><dt>{{t('desk.completedAt')}}</dt><dd>{{localTime(current.completedAt)}}</dd></div>
                <div v-if="current.completedAt || current.status==='transferring'"><dt>{{t('desk.elapsed')}}</dt><dd>{{formatElapsed(current)}}</dd></div>
                <div v-if="current.status==='transferring'"><dt>{{t('transfers.speed')}}</dt><dd>{{formatSpeed(current.speedBytesPerSecond)}}</dd></div>
                <div v-if="current.status==='transferring' && current.remainingSeconds!=null"><dt>{{t('transfers.remaining')}}</dt><dd>{{formatRemaining(current.remainingSeconds)}}</dd></div>
                <div v-if="current.chunkTotal"><dt>{{t('transfers.chunkProgress')}}</dt><dd>{{current.chunkDone ?? 0}} / {{current.chunkTotal}}</dd></div>
                <div v-if="current.dispatchAttempt || current.retryCount"><dt>{{t('transfers.retryCountLabel')}}</dt><dd>{{current.dispatchAttempt || current.retryCount}}</dd></div>
                <div v-if="current.status==='completed'"><dt>{{t('transfers.savePath')}}</dt>
                  <dd>{{ current.direction==='upload_to_host' ? current.savePath || settingsStore.receiveFolder : t('flight.remotePath') }}</dd>
                </div>
              </dl>
              <p v-if="current.error" class="ln-alert">{{current.error}}</p>
              <p v-if="isOutgoingInvitation(current)" class="ln-sub">{{ t('desk.pendingBrowser') }}</p>
              <div class="ln-head-actions">
                <AppButton v-if="canPause(current)" :loading="actionId===current.id" @click="handlePause(current)">
                  <Play v-if="current.status==='paused'" :size="15"/><Pause v-else :size="15"/>
                  {{t(current.status==='paused'?'transfers.resume':'transfers.pause')}}
                </AppButton>
                <AppButton v-if="retryableTask(current) && !current.dispatchId" @click="handleRetry(current.id)">
                  <RotateCcw :size="15"/>{{t("transfers.retry")}}
                </AppButton>
                <AppButton v-if="isActiveTask(current)" variant="secondary" @click="requestCancel(current)">
                  <X :size="14"/>{{ t(isOutgoingInvitation(current)?'home.withdrawRequest':'transfers.cancel') }}
                </AppButton>
                <RouterLink v-if="current.dispatchId" class="ln-link" :to="{name:'home',query:{dispatch:current.dispatchId}}">
                  <Network :size="15"/>{{t("flight.show")}}
                </RouterLink>
                <RouterLink v-if="current.direction==='upload_to_host' && current.status==='completed'"
                  class="ln-link" :to="{name:'received',query:{task:current.id}}">
                  <FolderOpen :size="15"/>{{ t("desk.inboxTitle") }}
                </RouterLink>
              </div>
            </div>
          </div>
          <div v-else class="ln-empty blank-detail">
            <FileSearch :size="34"/><h2>{{t("desk.transferDetails")}}</h2><p class="ln-sub">{{t("desk.pickTask")}}</p>
          </div>
        </Transition>
      </aside>
    </div>
    <!-- audit-10: cancel needs explicit confirmation (progress is lost and
         the row cannot self-recover) -->
    <ConfirmDialog
      :visible="cancelTarget != null"
      :title="t('transfers.cancelConfirmTitle')"
      :description="t('transfers.cancelConfirmDescription', { name: cancelTarget?.files[0]?.name ?? '' })"
      :confirm-label="t('transfers.cancel')"
      tone="danger"
      @confirm="confirmCancel"
      @cancel="cancelTarget = null"
    />
    <!-- audit-11: batch delete confirmation; received files stay on disk -->
    <ConfirmDialog
      :visible="batchDeleteVisible"
      :title="t('transfers.deleteConfirmTitle')"
      :description="t('transfers.deleteConfirmDescription', { count: selectedIds.length })"
      :confirm-label="t('transfers.batchDelete')"
      tone="danger"
      @confirm="confirmBatchDelete"
      @cancel="batchDeleteVisible = false"
    />
  </div>
</template>

<style scoped>
.browser-head {padding:17px 20px 0;}
.browser-tools {margin:0 -20px;padding:14px 20px;border-block:1px solid var(--color-border);}
.batch-bar {flex-wrap:wrap;padding:12px 0;}
.table-body {padding:7px 10px 10px;}
.loading {display:grid;gap:8px;padding:16px;}
.transfer-row {display:flex;align-items:center;gap:12px;padding:0 13px 0 11px;border-radius:var(--radius-md);border:1px solid transparent;}
.transfer-row + .transfer-row {margin-top:3px;}
.transfer-row:hover {background:var(--color-hover);}
.transfer-row.current {border-color:color-mix(in srgb,var(--color-brand-primary) 27%,transparent);background:var(--color-selected);}
.task-target {flex:1;min-width:0;display:flex;gap:13px;align-items:center;padding:16px 0;text-align:left;background:none;color:inherit;border:0;cursor:pointer;font-size:var(--text-base);}
.task-target .file-mark {width:40px;height:42px;}
.task-body {min-width:0;flex:1;}
.task-heading,.task-meta,.task-state {display:flex;align-items:center;gap:7px;}
.task-heading strong {font-weight:var(--weight-semibold);}
.task-meta {margin-top:4px;font-size:var(--text-xs);}
.task-meta svg {flex:none;}
.task-state {font-weight:var(--weight-medium);color:var(--color-text-secondary);font-size:var(--text-sm);justify-content:flex-end;}
.task-tail {text-align:right;flex:none;}
.task-tail small {color:var(--color-text-secondary);display:block;margin-top:5px;font-size:var(--text-xs);}
.task-state.badge--success {color:var(--ln-good);}
.task-state.badge--warning {color:var(--ln-wait);}
.task-state.badge--error {color:var(--color-state-error);}
.meter {display:block;width:100%;border-radius:var(--radius-full);height:4px;background:var(--color-border);overflow:hidden;margin-top:8px;}
.meter i {height:100%;display:block;background:linear-gradient(to right,var(--color-brand-primary),var(--color-accent));border-radius:inherit;}
.detail-progress {margin:0;height:6px;}
.transfer-detail {padding:19px 21px;}
.side-title {margin-bottom:16px;}
.journey {padding:19px 12px 16px;border-radius:var(--radius-md);text-align:center;}
.pair-icons {display:grid;grid-template-columns:64px 1fr 64px;margin:0 9%;align-items:center;justify-items:center;}
.pair-icons .device-art {width:61px;height:61px;}
.pair-names {display:grid;grid-template-columns:1fr 1fr;gap:16px;font-size:var(--text-xs);font-weight:var(--weight-medium);overflow-wrap:anywhere;margin-top:6px;}
.journey-line,.empty-trace {display:flex;align-items:center;justify-content:center;gap:3px;width:100%;min-width:0;color:var(--color-brand-primary);}
.journey-line::before,.journey-line::after,.empty-trace i {content:'';height:2px;flex:1;min-width:8px;background:repeating-linear-gradient(to right,currentColor 0 3px,transparent 3px 6px);}
.journey-line.done {color:var(--ln-good);}
.journey-line.done::before,.journey-line.done::after {background:var(--color-state-success);}
.journey-line .ok {display:grid;place-items:center;border-radius:50%;width:21px;height:21px;color:white;background:var(--color-state-success);}
.empty-trace{max-width:150px;margin-bottom:8px;}
.detail-content {display:grid;grid-template-columns:minmax(0,1fr);gap:12px;padding-top:18px;}
.manifest {display:grid;gap:9px;max-height:210px;overflow:auto;border-bottom:1px solid var(--color-border);padding-bottom:14px;}
.ln-mini-file {font-size:var(--text-sm);}
.manifest-item {min-width:0;}
.manifest-item details {margin:7px 0 0 42px;}
.manifest-item summary {color:var(--color-text-brand);font-size:var(--text-xs);cursor:pointer;overflow-wrap:anywhere;}
.manifest-item code {display:block;user-select:text;font-family:var(--font-mono);font-size:var(--text-xs);overflow-wrap:anywhere;padding:8px;margin-top:4px;background:var(--color-surface-inset);border-radius:var(--radius-md);}
.ln-head-actions:empty {display:none;}
.ln-facts dd {user-select:text;}
.blank-detail>svg {color:var(--color-text-brand);}
@container workspace (max-width:890px) {
 .task-target {gap:9px;}.task-target .file-mark{width:30px;height:34px;}.transfer-row{padding:0 8px;gap:6px;}
 .task-meta,.task-state,.task-tail small{font-size:var(--text-xs);}
 .browser-head,.transfer-detail{padding-inline:14px;}.browser-tools{margin-inline:-14px;padding-inline:14px;}
}
@container workspace (max-width:705px){
 .pair-icons{max-width:280px;margin:auto;}.pair-names{max-width:334px;margin:6px auto 0;}
 .table-body{max-height:350px;overflow:auto;}
}
@media(prefers-reduced-motion:no-preference){
 .transfer-row {transition:background var(--transition-normal), border-color var(--transition-normal);}
 .meter i {transition:width .28s ease-out;}
 .journey-line.moving::before,.journey-line.moving::after {animation:route-move .72s linear infinite;}
 .transfer-row .file-mark {transition:transform var(--transition-spring);}
 .transfer-row.current .file-mark {transform:translateY(-2px);}
}
@keyframes route-move {to{background-position:18px center;}}
</style>
