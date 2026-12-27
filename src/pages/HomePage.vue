<script setup lang="ts">
import { platformLabel } from "@/utils/format";
import { ref, computed, onMounted, onUnmounted, inject, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import FirstLaunchGuide from "@/components/onboarding/FirstLaunchGuide.vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  Radar, Orbit, Check, X, ArrowRight, ArrowLeftRight, Clock3, FolderPlus,
  Send, QrCode, Plus, Network, ArrowUpRight, CheckCircle2,
  AlertCircle, MonitorSmartphone, ChevronRight, Wifi, FilePlus2,
} from "lucide-vue-next";
import { activeMembers, deliverable } from "@/utils/dispatch";
import ParcelArt from "@/components/common/ParcelArt.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
import FileMark from "@/components/common/FileMark.vue";
import DispatchBoard from "@/components/transfer/DispatchBoard.vue";
import { isOutgoingInvitation } from "@/utils/transferState";
import { useDevicesStore } from "@/stores/devices";
import { useAppStore } from "@/stores/app";
import { useSettingsStore } from "@/stores/settings";
import { useTransfersStore } from "@/stores/transfers";
import { getFileMetadata, isTauri, pickFiles, sendFilesToDevices } from "@/services/tauri";
import { formatRelativeTime, formatBytes } from "@/utils/format";
import { openConnectPanelKey } from "@/composables/useConnectPanel";
import type { Device } from "@/types";
import { useLocale } from "@/i18n";
import { elasticPop, useListEnter } from "@/utils/motion";
import AppButton from "@/components/ui/AppButton.vue";
import Skeleton from "@/components/ui/Skeleton.vue";

const devicesStore = useDevicesStore();
const appStore = useAppStore();
const settingsStore = useSettingsStore();
const transfersStore = useTransfersStore();
const { t, locale } = useLocale();

// Opens the connect panel hosted by DesktopLayout (查看连接地址)
const openConnectPanel = inject(openConnectPanelKey, () => {});

const selectedDevice = computed(() => devicesStore.selectedDevice);
const multiple = ref(false);
const selectedIds = ref<string[]>([]);
const available = computed(() => devicesStore.devices.filter(deliverable));
const deviceById = (id: string) => devicesStore.devices.find(row => row.id === id);
const hasMissingTarget = computed(() => multiple.value && selectedIds.value.some(id => !deliverable(deviceById(id))));
const allSelected = computed(() => selectedIds.value.length > 0 && available.value.every(row => selectedIds.value.includes(row.id)));
const marked = (id: string) => multiple.value ? selectedIds.value.includes(id) : selectedDevice.value?.id === id;
const route = useRoute();
const router = useRouter();
const focusedDispatch = ref("");
watch(() => route.query.dispatch, id => {
  if (typeof id === "string" && id) {
    focusedDispatch.value = id;
    multiple.value = true;
  }
}, { immediate:true });
function leaveBoard(){
  focusedDispatch.value = "";
  if (route.query.dispatch) void router.replace({name:"home"});
}
const dispatches = computed(() => [...new Set(transfersStore.transfers
  .filter(task => task.dispatchId && task.direction === "download_from_host")
  .sort((a,b) => Date.parse(b.createdAt)-Date.parse(a.createdAt)).map(task => task.dispatchId!))]);
const members = computed(() => activeMembers(transfersStore.transfers, focusedDispatch.value));
const aiming = ref(false);
const readyToChoose = computed(() => appStore.serverRunning && available.value.length > 0);

function toggleMode(next: boolean) {
  if (sendStatus.value !== "idle") return;
  leaveBoard();
  if (next && !multiple.value && selectedDevice.value && deliverable(selectedDevice.value)) {
    selectedIds.value = [selectedDevice.value.id];
  }
  if (!next) selectedIds.value = [];
  multiple.value = next;
  sendError.value = null;
}

function selectAvailable() {
  selectedIds.value = allSelected.value ? [] : available.value.map(row=>row.id);
}

let unlistenNativeDrop: UnlistenFn | null = null;
let mounted = true;

onMounted(async () => {
  void devicesStore.fetchDevices();
  if (!isTauri()) return;

  const off = await getCurrentWindow().onDragDropEvent((event) => {
    if (event.payload.type === "enter" || event.payload.type === "over") {
      isDragging.value = true;
    } else if (event.payload.type === "leave") {
      isDragging.value = false;
    } else {
      isDragging.value = false;
      void addPendingFilesFromPaths(event.payload.paths);
    }
  });
  if (mounted) unlistenNativeDrop = off;
  else off();
});

onUnmounted(() => {
  mounted = false;
  unlistenNativeDrop?.();
  window.removeEventListener("keydown", onGlobalKeydown);
});

// audit-26 (partial): Ctrl/Cmd+Enter fires the primary send action when the
// composer is in a sendable state — the one shortcut this screen truly needs.
function canSend(): boolean {
  return (
    sendStatus.value === "idle" &&
    pendingFiles.value.length > 0 &&
    !members.value.length && appStore.serverRunning &&
    (multiple.value ? selectedIds.value.length >= 2 && !hasMissingTarget.value : deliverable(selectedDevice.value ?? undefined))
  );
}

function onGlobalKeydown(event: KeyboardEvent) {
  if (event.repeat || event.isComposing || event.defaultPrevented ||
      document.querySelector('[role="dialog"],dialog[open]')) return;
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter" && canSend()) {
    event.preventDefault();
    void handleSend();
  }
}

onMounted(() => window.addEventListener("keydown", onGlobalKeydown));

// Pending files - in Tauri mode these hold real file paths
const pendingFiles = computed(() => transfersStore.pendingFiles);

// Send state
const sendStatus = ref<"idle" | "waiting" | "sending">("idle");
const sendError = ref<string | null>(null);
const withdrawing = ref<string | null>(null);
const invitations = computed(() => transfersStore.transfers.filter(task => isOutgoingInvitation(task) && !task.dispatchId));
const pendingSize = computed(() => formatBytes(pendingFiles.value.reduce((sum, file) => sum + file.size, 0)));
const nextAction = computed(() => {
  if (!appStore.serverRunning) return t("desk.startHint");
  if (members.value.length || multiple.value) return t("flight.manySub");
  return t("flight.subtitle");
});
const chosen = computed(() => {
  if (multiple.value) {
    if (hasMissingTarget.value) return t("flight.offline");
    return selectedIds.value.length < 2 ? t("flight.notEnough") : selectedIds.value.map(peerName).join("、");
  }
  return selectedDevice.value && deliverable(selectedDevice.value)
    ? t("flight.selected", {name:selectedDevice.value.name}) : t("flight.noTargets");
});

async function withdrawRequest(id: string) {
  if (withdrawing.value || !transfersStore.transfers.some(task=>task.id === id && isOutgoingInvitation(task))) return;
  withdrawing.value = id;
  try {
    if (await transfersStore.cancelTransfer(id)) appStore.pushToast("info",t("home.requestWithdrawn"));
    await transfersStore.fetchTransfers();
  } finally { withdrawing.value = null; }
}

// Drag state
const isDragging = ref(false);

// Display row shape for the 最近传输 list
interface RecentTransferRow {
  id: string;
  fileName: string;
  fileCount: number;
  src: string;
  dest: string;
  progress: number;
  time: string;
  size: string;
  status: string;
}

function peerName(id: string): string {
  if (id === "local") return t("flight.host");
  return devicesStore.devices.find((d) => d.id === id)?.name ?? id;
}

function statusLabel(status: string): string {
  const map: Record<string, string> = {
    pending: t("transfer.status.waiting"),
    waiting: t("transfer.status.waiting"),
    requesting: t("transfer.status.requesting"),
    awaiting_acceptance: t("transfer.status.awaitingAcceptance"),
    accepted: t("transfer.status.accepted"),
    transferring: t("transfer.status.transferring"),
    paused: t("transfer.status.paused"),
    verifying: t("transfer.status.verifying"),
    completed: t("transfer.status.completed"),
    rejected: t("transfer.status.rejected"),
    expired: t("transfer.status.expired"),
    cancelled: t("transfer.status.cancelled"),
    failed: t("transfer.status.failed"),
  };
  return map[status] ?? status;
}

function statusBadgeClass(status: string): string {
  if (["completed", "transferring", "accepted"].includes(status))
    return "badge--success";
  if (["failed", "rejected", "cancelled"].includes(status))
    return "badge--error";
  if (["paused", "verifying", "awaiting_acceptance"].includes(status))
    return "badge--warning";
  return "badge--neutral";
}

// Recent transfers always come from the real transfer store.
const recentTransfers = computed<RecentTransferRow[]>(() => {
  const latest = transfersStore.transfers
    .slice()
    .sort(
      (a, b) =>
        new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
    )
    .slice(0, 5);

  if (latest.length > 0) {
    return latest.map((transfer) => ({
      id: transfer.id,
      fileName: transfer.files[0]?.name ?? t("home.fileName"),
      fileCount: transfer.files.length,
      src: peerName(transfer.sourceDeviceId),
      dest: peerName(transfer.targetDeviceId),
      progress: transfer.progress,
      time: formatRelativeTime(transfer.completedAt ?? transfer.createdAt),
      size: formatBytes(transfer.totalBytes),
      status: transfer.status,
    }));
  }
  return [];
});

function formatSize(bytes: number): string {
  return formatBytes(bytes);
}

// Rows only animate when the visible set changes, not on clock ticks.
const recentTableRef = ref<HTMLElement | null>(null);
useListEnter(
  () => recentTransfers.value.map((row) => row.id).join(","),
  () => recentTableRef.value?.querySelectorAll(".recent-row:not(.recent-row--header)")
);

function selectDevice(device: Device) {
  if (sendStatus.value !== "idle") return;
  if (multiple.value && selectedIds.value.includes(device.id)) {
    selectedIds.value = selectedIds.value.filter(id => id !== device.id);
    return;
  }
  if (!device.approved) {
    appStore.pushToast(
      "warning",
      t("home.deviceNotAuthorized"),
      t("home.deviceNotAuthorizedDescription", { name: device.name })
    );
    return;
  }
  if (!device.online) {
    appStore.pushToast(
      "warning",
      t("home.deviceOffline"),
      t("home.deviceOfflineDescription", { name: device.name })
    );
    return;
  }
  if (multiple.value) selectedIds.value = [...selectedIds.value,device.id];
  else devicesStore.selectDevice(device.id);
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error && error.message.trim()) return error.message;
  if (typeof error === "string" && error.trim()) return error;
  if (typeof error === "object" && error !== null) {
    const value = error as { message?: unknown; error?: unknown };
    if (typeof value.message === "string" && value.message.trim()) return value.message;
    if (typeof value.error === "string" && value.error.trim()) return value.error;
  }
  return t("home.sendRequestFailed");
}

function removePendingFile(id: string) {
  transfersStore.removePendingFile(id);
}

const dropZoneRef = ref<HTMLElement | null>(null);

function onDragEnter(e: DragEvent) {
  e.preventDefault();
  // Elastic acknowledgment fires once per entry (isDragging guards re-fires
  // while hovering children).
  if (!isDragging.value) elasticPop(dropZoneRef.value, 1.015);
  isDragging.value = true;
}

function onDragOver(e: DragEvent) {
  e.preventDefault();
  isDragging.value = true;
}

function onDragLeave(e: DragEvent) {
  e.preventDefault();
  isDragging.value = false;
}

function onDrop(e: DragEvent) {
  e.preventDefault();
  isDragging.value = false;
  // Native windows provide absolute paths through onDragDropEvent above.
  if (isTauri()) return;
  if (e.dataTransfer?.files) {
    addPendingFiles(Array.from(e.dataTransfer.files));
  }
}

// Hidden file input ref
const fileInputRef = ref<HTMLInputElement | null>(null);

async function openFilePicker() {
  if (isTauri()) {
    try {
      addPendingFiles(await pickFiles());
    } catch {
      appStore.pushToast("error", t("home.readFileFailed"), t("home.readFileFailedDescription"));
    }
    return;
  }
  fileInputRef.value?.click();
}

function onFileInputChange(e: Event) {
  const input = e.target as HTMLInputElement;
  if (input.files && input.files.length > 0) {
    addPendingFiles(Array.from(input.files));
  }
  // Reset input so the same file can be selected again
  input.value = "";
}

/**
 * Reject files larger than the configured maxFileSize (when the limit is > 0),
 * warning the user about each rejected file. Returns PendingFile entries for
 * the accepted files only.
 */
type PendingFileInput = { name: string; size: number; path?: string };

function addPendingFiles(files: PendingFileInput[]) {
  sendError.value = null;
  const accepted = filterOversized(files);
  const known = new Set(pendingFiles.value.map(file=>file.path).filter(Boolean));
  const unique = accepted.filter(file=>{
    if (!file.path) return true;
    if (known.has(file.path)) return false;
    known.add(file.path);
    return true;
  });
  if (unique.length) leaveBoard();
  transfersStore.addPendingFiles(unique);
  if (unique.length < accepted.length) {
    appStore.pushToast("info", t("desk.duplicate", { count:accepted.length - unique.length }));
  }
}

async function addPendingFilesFromPaths(paths: string[]) {
  try {
    addPendingFiles(await getFileMetadata(paths));
  } catch (error) {
    console.error("[home] Failed to read dropped files:", error);
    appStore.pushToast("error", t("home.readFileFailed"), t("home.readFileFailedDescription"));
  }
}

function filterOversized(files: PendingFileInput[]): PendingFileInput[] {
  const limit = settingsStore.maxFileSize;
  const accepted: PendingFileInput[] = [];
  const rejected: string[] = [];
  files.forEach((file) => {
    if (limit > 0 && file.size > limit) {
      rejected.push(file.name);
      return;
    }
    accepted.push(file);
  });
  if (rejected.length > 0) {
    appStore.pushToast(
      "warning",
      t("home.fileTooLarge"),
      t("home.skippedOversized", {
        count: rejected.length,
        names: rejected.join(locale.value === "zh-CN" ? "、" : ", "),
      })
    );
  }
  return accepted;
}

async function handleSend() {
  if (!canSend()) return;
  const targets = multiple.value ? selectedIds.value.slice() : [selectedDevice.value!.id];
  const batch = pendingFiles.value.slice();
  sendStatus.value = "sending";
  sendError.value = null;
  try {
    if (!isTauri()) throw new Error(t("home.browserCannotRead"));
    const paths = batch.map(file=>file.path).filter((item): item is string=>Boolean(item));
    if (paths.length !== batch.length) throw new Error(t("home.noFilePaths"));
    if (targets.length > 1) {
      const result = await sendFilesToDevices(paths,targets);
      if (!result.dispatchId || result.members?.length !== targets.length || !result.members.every(row=>row.success)) {
        throw new Error(t("flight.limit"));
      }
      focusedDispatch.value = result.dispatchId;
      selectedIds.value = [];
    } else {
      await transfersStore.sendFiles(paths,targets[0]);
    }
    const sent = new Set(batch.map(item=>item.id));
    transfersStore.pendingFiles = pendingFiles.value.filter(item=>!sent.has(item.id));
    await transfersStore.fetchTransfers();
    if (pendingFiles.value.length) leaveBoard();
  } catch (error: unknown) {
    sendError.value = getErrorMessage(error);
    appStore.pushToast("error",t("home.sendFailedTitle"),sendError.value);
  } finally {
    sendStatus.value = "idle";
  }
}

const sendBtnLabel = computed(() => {
  if (sendStatus.value!=="idle") return t("home.sending");
  if (multiple.value) return selectedIds.value.length > 1
    ? t("flight.send",{count:selectedIds.value.length}) : t("flight.multiple");
  return t("home.sendCount",{count:pendingFiles.value.length});
});
</script>

<template>
  <div class="home-page" @dragleave.self="onDragLeave" @dragover="onDragOver" @drop.stop="onDrop">
    <header class="page-header">
      <div>
        <h1>{{ t("home.title") }}</h1>
        <p>{{ nextAction }}</p>
      </div>
      <div class="mode" role="group" :aria-label="t('flight.mode')" :class="{multi:multiple}">
        <button type="button" :aria-pressed="!multiple" @click="toggleMode(false)">
          <MonitorSmartphone :size="16" />{{ t("flight.single") }}
        </button>
        <button type="button" :aria-pressed="multiple" @click="toggleMode(true)">
          <Network :size="16" />{{ t("flight.many") }}
        </button>
      </div>
    </header>

    <FirstLaunchGuide v-if="isTauri()" @select="openFilePicker" @connect="openConnectPanel" />

    <div v-if="invitations.length" class="desk-requests">
      <TransitionGroup name="invite">
        <div v-for="task in invitations" :key="task.id" class="desk-request">
          <div class="live-dot"><Clock3 :size="19" aria-hidden="true"/></div>
          <div class="request-copy">
            <strong>{{ t("desk.awaiting", {name:peerName(task.targetDeviceId)}) }}</strong>
            <small>{{ task.files[0]?.name }} · {{ t("desk.fileCount", {count:task.files.length}) }} · {{ formatBytes(task.totalBytes) }}</small>
          </div>
          <AppButton size="sm" variant="secondary" :loading="withdrawing===task.id" :disabled="!!withdrawing"
            @click="withdrawRequest(task.id)">{{ t("home.withdrawRequest") }}</AppButton>
        </div>
      </TransitionGroup>
    </div>

    <div class="content-card">
      <Transition name="surface" mode="out-in">
        <DispatchBoard v-if="members.length" :tasks="members" :pending="withdrawing"
          @withdraw="withdrawRequest" @back="leaveBoard" />
        <div v-else class="send-desk">
          <section class="devices-section">
            <header class="section-header">
              <Radar :size="18" class="section-icon"/>
              <h2>{{ t("home.nearbyDevices") }}</h2>
              <span v-if="!multiple && available.length" class="meta">{{ t("flight.available",{count:available.length}) }}</span>
              <button v-else-if="multiple && (available.length || selectedIds.length)" type="button" class="plain-btn"
                @click="selectAvailable">{{ t(allSelected?'flight.none':'flight.all') }}</button>
            </header>
            <div class="device-table">
              <button v-for="device in devicesStore.devices" :key="device.id" type="button" class="device-row"
                :aria-pressed="marked(device.id)" :aria-label="device.name"
                :class="{ 'device-row--selected':marked(device.id), 'device-row--offline':!deliverable(device) }"
                :disabled="sendStatus!=='idle'" @click="selectDevice(device)">
                <DeviceArt :type="device.deviceType" :platform="device.platform" :offline="!deliverable(device)"/>
                <span class="device-content">
                  <strong :title="device.name">{{ device.name }}</strong>
                  <small><i class="status-dot" />{{ platformLabel(device.platform) }} · {{ !device.approved ? t("home.unapproved") : device.online ? t("home.online") : t("home.offline") }}</small>
                </span>
                <span class="device-check" :class="{square: multiple}">
                  <Check v-if="marked(device.id)" :size="12" :stroke-width="3" />
                </span>
              </button>
              <div v-if="!devicesStore.devices.length" class="pair-intro">
                <template v-if="devicesStore.isLoading"><Skeleton v-for="i in 3" :key="i" width="100%" height="48px"/></template>
                <template v-else>
                  <div class="pair-orbit"><QrCode :size="26"/></div>
                  <strong>{{ t(appStore.serverRunning?'flight.newClient':'desk.serviceOff') }}</strong>
                  <p>{{ t(appStore.serverRunning?'flight.newHint':'desk.startSteps') }}</p>
                </template>
              </div>
            </div>
            <AppButton class="pair-action" variant="secondary" v-if="appStore.serverRunning" @click="openConnectPanel">
              <QrCode :size="16"/>{{ t("home.connectionAddress") }}
            </AppButton>
            <AppButton class="pair-action" v-else @click="appStore.startServer"><Wifi :size="16"/>{{ t("app.startService") }}</AppButton>
            <RouterLink v-if="isTauri()" class="peer-shortcut" :to="{name:'peer'}"><Orbit :size="15"/>{{t("peer.goPeer")}}<ChevronRight :size="14"/></RouterLink>
          </section>
          <section class="composer" :class="{ 'is-dragging':isDragging, 'has-files':pendingFiles.length }">
            <header v-if="pendingFiles.length" class="section-header">
              <FolderPlus :size="17" class="section-icon"/>
              <h2>{{ t("home.pendingFiles") }}</h2>
              <span>{{ t("desk.fileCount",{count:pendingFiles.length}) }} · {{ pendingSize }}</span>
              <button class="plain-btn" type="button" :disabled="sendStatus!=='idle'" @click="transfersStore.clearPendingFiles();sendError=null">{{ t('flight.clear') }}</button>
            </header>
            <button type="button" ref="dropZoneRef" class="drop-zone" :class="{ 'drop-zone--compact':pendingFiles.length }"
              :aria-label="t(pendingFiles.length ? 'desk.add' : 'mobile.chooseFiles')" @click="openFilePicker" @mouseenter="aiming=true" @mouseleave="aiming=false"
              @focus="aiming=true" @blur="aiming=false" @dragenter="onDragEnter" @dragleave="onDragLeave">
              <template v-if="!pendingFiles.length">
                <ParcelArt :active="aiming || isDragging"/>
                <strong>{{ t(isDragging?'flight.drop':'flight.picker') }}</strong>
                <span class="file-hint">{{ t(readyToChoose?'flight.sub':'flight.empty') }}</span>
                <span class="choose-files"><FilePlus2 :size="16"/>{{ t("mobile.chooseFiles") }}</span>
              </template>
              <template v-else><Plus :size="16" />{{ t(isDragging?'flight.drop':'desk.add') }}</template>
            </button>
            <section v-if="pendingFiles.length" class="file-tray">
              <TransitionGroup name="file" tag="div" class="file-list">
                <div v-for="file in pendingFiles" :key="file.id" class="file-item">
                  <FileMark :name="file.name" />
                  <span class="file-name" :title="file.name">{{ file.name }}</span>
                  <span class="file-size">{{ formatSize(file.size) }}</span>
                  <button type="button" class="file-action" :disabled="sendStatus!=='idle'"
                    :aria-label="t('batch.remove',{name:file.name})" :title="t('home.remove')" @click="removePendingFile(file.id)">
                    <X :size="15"/>
                  </button>
                </div>
              </TransitionGroup>
              <p v-if="sendError" role="alert" class="send-error">{{ sendError }}</p>
              <div class="send-actions">
                <span class="destination" role="status" :title="chosen"><ArrowRight :size="15"/><span>{{ chosen }}</span></span>
                <AppButton :title="t('flight.keys')" :disabled="!canSend()" :loading="sendStatus!=='idle'" @click="handleSend">
                  <Send :size="15"/>{{ sendBtnLabel }}
                </AppButton>
              </div>
            </section>
          </section>
        </div>
      </Transition>
    </div>

    <section class="recent-section">
      <header class="section-header">
        <ArrowLeftRight :size="17" class="section-icon"/>
        <h2>{{ t("home.recentTransfers") }}</h2>
        <button v-if="dispatches.length && !members.length" type="button" class="plain-btn" @click="multiple=true;focusedDispatch=dispatches[0]">
          <Network :size="14"/>{{ t("flight.last") }}
        </button>
        <RouterLink class="desk-all" :to="{name:'transfers'}">{{ t("desk.all") }}<ChevronRight :size="15"/></RouterLink>
      </header>
      <div v-if="transfersStore.isLoading" class="recent-table" aria-busy="true">
        <Skeleton v-for="i in 2" :key="i" width="100%" height="44px" />
      </div>
      <div v-else ref="recentTableRef" class="recent-table">
        <RouterLink v-for="item in recentTransfers" :key="item.id" class="recent-row" :to="{name:'transfers',query:{task:item.id}}">
          <span class="recent-filename">
            <FileMark :name="item.fileName" />
            <span class="file-name" :title="item.fileName">{{ item.fileName }}</span>
            <small v-if="item.fileCount>1" class="more-files">+{{ item.fileCount-1 }}</small>
          </span>
          <span class="recent-target"><span>{{ item.src }}</span><ArrowRight :size="13"/><span>{{ item.dest }}</span></span>
          <span class="recent-size">{{ item.size }}</span>
          <span class="recent-status" :class="statusBadgeClass(item.status)">
            <CheckCircle2 v-if="item.status==='completed'" :size="14"/>
            <AlertCircle v-else-if="['failed','rejected','cancelled'].includes(item.status)" :size="14"/>
            <Clock3 v-else :size="14"/>
            <span>{{ statusLabel(item.status) }}</span>
            <template v-if="item.status==='transferring'">{{ Math.floor(item.progress*100) }}%</template>
          </span>
          <span class="recent-time">{{ item.time }}</span>
          <ArrowUpRight class="row-arrow" :size="15" />
        </RouterLink>
        <div v-if="!recentTransfers.length" class="recent-empty"><Clock3 :size="17"/>{{ t("desk.historyHint") }}</div>
      </div>
    </section>
    <input ref="fileInputRef" type="file" multiple hidden @change="onFileInputChange" />
  </div>
</template>

<style scoped>
.home-page {
  container:desk / inline-size; max-width:var(--content-max-width); margin:0 auto; padding:8px 2px 24px;
  font-size:var(--text-base); color:var(--color-text-primary);
}
.page-header,.section-header,.mode,.mode button,.device-row,.desk-request,.send-actions,
.file-item,.file-action,.destination,.plain-btn,.desk-all,.recent-filename,.recent-target,
.recent-status,.recent-empty,.choose-files { display:flex; align-items:center; }
.page-header { justify-content:space-between; margin:0 0 22px; gap:18px; flex-wrap:wrap; }
h1,h2,p { margin:0; }
h1 { font-size:clamp(24px,2.3vw,30px); letter-spacing:-.035em; line-height:1.27; font-weight:var(--weight-bold); }
.page-header p { margin-top:6px; color:var(--color-text-secondary); font-size:var(--text-base); }
button { font:inherit; cursor:pointer; }
button:disabled { cursor:not-allowed; }
button:focus-visible,a:focus-visible { outline:3px solid var(--color-ring); outline-offset:2px; }
.mode { padding:4px; border:1px solid var(--color-border); border-radius:var(--radius-lg);
  background:var(--color-surface-inset); position:relative; isolation:isolate; }
.mode::before { content:''; position:absolute; left:4px; top:4px; bottom:4px; width:calc(50% - 4px);
  border-radius:var(--radius-md); background:var(--color-surface-card); box-shadow:var(--shadow-card); z-index:-1; }
.mode.multi::before { transform:translateX(100%); }
.mode button { border:0; color:var(--color-text-secondary); background:transparent; padding:0 14px; flex:1;
  min-width:119px; gap:7px; justify-content:center; white-space:nowrap; height:34px; font-size:var(--text-sm);
  border-radius:var(--radius-md); font-weight:var(--weight-medium); }
.mode button[aria-pressed=true] { color:var(--color-text-brand); font-weight:var(--weight-semibold); }
.mode:lang(en) button { min-width:162px; }
.content-card,.recent-table { background:var(--color-surface-card); border:1px solid var(--color-border);
  border-radius:var(--radius-lg); box-shadow:var(--shadow-card); }
.content-card { overflow:hidden; }
.send-desk { display:grid; grid-template-columns:clamp(285px,32%,370px) minmax(0,1fr); }
.devices-section,.composer { display:flex; flex-direction:column; min-width:0; padding:22px 24px;
  min-height:clamp(338px,43vh,410px); }
.devices-section { border-right:1px solid var(--color-border); }
.section-header { gap:8px; min-height:26px; font-size:var(--text-xs); color:var(--color-text-secondary); }
.section-header h2 { font-size:var(--text-md); font-weight:var(--weight-semibold); color:var(--color-text-primary); }
.section-icon { color:var(--color-text-brand); }
.meta,.plain-btn { margin-left:auto; }
.plain-btn,.desk-all { padding:3px 0; border:0; gap:4px; color:var(--color-text-brand);
  background:none; font-size:var(--text-sm); text-decoration:none; font-weight:var(--weight-medium); }
.plain-btn:hover,.desk-all:hover { color:var(--color-brand-primary-hover); }
.device-table { display:flex; flex-direction:column; flex:1; gap:5px; margin:14px -6px; overflow:auto; max-height:340px; }
.device-row { width:100%; text-align:left; gap:10px; padding:9px 11px 9px 7px; border:1px solid transparent;
  background:none; color:var(--color-text-primary); border-radius:var(--radius-md); }
.device-row:hover { background:var(--color-hover); }
.device-row--selected,.device-row--selected:hover { background:var(--color-selected); border-color:color-mix(in srgb,var(--color-brand-primary) 35%,transparent); }
.device-row--offline { color:var(--color-text-secondary); }
.device-row--offline:not(.device-row--selected) {cursor:not-allowed;}
.device-content { min-width:0; flex:1; display:grid; gap:5px; }
.device-content strong,.file-name,.recent-target>span,.destination>span,.request-copy small { white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.device-content strong,.desk-request strong { font-weight:var(--weight-semibold); }
.device-content small,.request-copy small { font-size:var(--text-xs); color:var(--color-text-secondary); }
.status-dot { display:inline-block; width:6px; height:6px; background:var(--color-state-success); border-radius:50%; vertical-align:2px; margin-right:6px; }
.device-row--offline .status-dot {background:var(--color-text-tertiary);}
.device-check { display:grid; place-items:center; width:18px; height:18px; border:1.5px solid var(--color-border-strong);
  border-radius:var(--radius-full); color:white; flex:none; }
.device-check.square {border-radius:5px;}
.device-row--selected .device-check { background:var(--color-brand-primary); border-color:var(--color-brand-primary); }
.pair-action { width:100%; }
.peer-shortcut{color:var(--color-text-brand);text-decoration:none;font-size:var(--text-sm);display:flex;align-items:center;gap:6px;justify-content:center;padding:7px 6px;margin:5px 0 -8px;border-radius:var(--radius-md);}
.peer-shortcut:hover{background:var(--color-brand-primary-soft);}
.peer-shortcut svg:last-child{transition:transform .2s;}
.peer-shortcut:hover svg:last-child{transform:translateX(3px);}
.pair-intro { margin:auto; padding:8px 14px; text-align:center; }
.pair-intro p { margin-top:7px; font-size:var(--text-sm); line-height:1.65; color:var(--color-text-secondary); }
.pair-orbit,.live-dot { margin:0 auto 16px; display:grid; place-items:center; width:46px; height:46px;
  color:var(--color-brand-primary); background:var(--color-brand-primary-soft); border-radius:var(--radius-full); }
.pair-orbit { position:relative; margin-bottom:22px; }
.pair-orbit::after { content:''; position:absolute; inset:-7px; border-radius:50%; border:1px solid var(--color-ring); }
.composer { padding:20px; }
.drop-zone { position:relative; overflow:hidden; display:flex; flex-direction:column; align-items:center; justify-content:center;
  width:100%; flex:1; padding:18px 12px 26px; border:1.5px dashed color-mix(in srgb,var(--color-brand-primary) 31%,var(--color-border));
  border-radius:var(--radius-lg); background:radial-gradient(ellipse at 50% 26%,var(--color-accent-soft) 0,transparent 45%),
    color-mix(in srgb,var(--color-brand-primary) 3%,var(--color-surface-card)); color:var(--color-text-primary); }
.drop-zone::before { content:''; position:absolute; inset:0; pointer-events:none; opacity:.48;
  background:radial-gradient(color-mix(in srgb,var(--color-brand-primary) 38%,transparent) .8px,transparent .9px) 50% 40% / 16px 16px;
  mask-image:linear-gradient(to bottom,black 0%,transparent 76%); }
.drop-zone:hover,.is-dragging .drop-zone { border-color:var(--color-brand-primary); background-color:var(--color-selected); }
.is-dragging .drop-zone { border-style:solid; }
.drop-zone strong { font-size:var(--text-lg); line-height:1.4; font-weight:var(--weight-semibold); }
.drop-zone .parcel { height:clamp(116px,18vh,170px); width:auto; max-width:94%; margin:-6px 0 6px; }
.file-hint { color:var(--color-text-secondary); font-size:var(--text-sm); margin:7px 0 17px; }
.choose-files {min-height:38px; padding:0 20px; font-weight:var(--weight-medium); color:white;
  gap:8px; background:var(--color-brand-primary); border-radius:var(--radius-md); box-shadow:0 3px 7px var(--color-brand-primary-soft); }
.drop-zone:hover .choose-files { background:var(--color-brand-primary-hover); }
.has-files { padding:22px 25px; }
.has-files .section-header { flex-wrap:wrap; }
.drop-zone--compact { flex:none; flex-direction:row; padding:11px; color:var(--color-text-brand); font-size:var(--text-sm); gap:6px; order:0;
  border-radius:var(--radius-md); margin-top:15px; }
.drop-zone--compact::before {display:none;}
.file-tray { flex:1; display:flex; flex-direction:column; }
.file-list { flex:1; max-height:248px; overflow:auto; padding:6px 0; }
.file-item { padding:9px 0; gap:12px; }
.file-item + .file-item { border-top:1px solid var(--color-border); }
.file-name { min-width:0; }
.file-size,.recent-size,.recent-time,.more-files { color:var(--color-text-secondary); font-size:var(--text-sm); font-variant-numeric:tabular-nums; }
.file-size { margin-left:auto; white-space:nowrap; }
.file-action { border:0; border-radius:var(--radius-md); background:none; color:var(--color-text-secondary); padding:7px; }
.file-action:hover { background:var(--color-state-error-soft); color:var(--color-state-error); }
.send-actions { gap:10px; padding-top:14px; border-top:1px solid var(--color-border); margin-top:auto; justify-content:space-between; }
.send-actions button { flex:none; }
.send-error { font-size:var(--text-sm); color:var(--color-state-error); margin:6px 0 10px; }
.destination { gap:7px; color:var(--color-text-secondary); min-width:0; font-size:var(--text-sm); }
.destination svg { color:var(--color-brand-primary); flex:none; }
.desk-requests { max-height:180px; overflow:auto; }
.desk-request { gap:12px; padding:14px 20px; background:var(--color-accent-soft); border-radius:var(--radius-lg); margin-bottom:16px; }
.live-dot { margin:0; color:var(--color-accent-deep); width:36px; height:36px; background:var(--color-surface-card); flex:none; }
.request-copy { min-width:0; flex:1; }
.request-copy small { display:block; margin-top:4px; }
.recent-section { margin-top:25px; }
.recent-section .section-header { margin-bottom:12px; }
.desk-all { margin-left:auto; }
.recent-section .plain-btn+.desk-all { margin-left:9px; }
.recent-table { padding:0 20px; }
.recent-row { display:grid; grid-template-columns:minmax(0,1.5fr) minmax(0,1.35fr) .58fr minmax(105px,.75fr) .52fr 16px;
  align-items:center; color:inherit; text-decoration:none; gap:16px; padding:12px 1px;
  min-height:59px; font-size:var(--text-sm); }
.recent-row:hover { background:var(--color-hover); }
.recent-row + .recent-row { border-top:1px solid var(--color-border); }
.recent-filename { gap:11px; min-width:0; font-weight:var(--weight-medium); font-size:var(--text-base); }
.more-files { background:var(--color-surface-inset); border-radius:var(--radius-sm); padding:1px 5px; font-size:var(--text-xs); }
.recent-target,.recent-time { color:var(--color-text-secondary); gap:7px; }
.recent-target svg,.recent-status svg { flex:none; }
.recent-status { gap:6px; font-size:var(--text-xs); }
.recent-status.badge--success { color:color-mix(in srgb,var(--color-state-success) 78%,var(--color-text-primary)); }
.recent-status.badge--warning { color:color-mix(in srgb,var(--color-state-warning) 64%,var(--color-text-primary)); }
.recent-status.badge--error { color:var(--color-state-error); }
.row-arrow { color:var(--color-text-tertiary); }
.recent-empty { color:var(--color-text-secondary); padding:24px 0; gap:10px; font-size:var(--text-sm); }
@container desk (max-width:885px) {
  .send-desk {grid-template-columns:minmax(245px,34%) minmax(0,1fr);}
  .devices-section,.composer { padding:18px; }
  .device-row {gap:5px; padding-inline:4px 8px; }
  .recent-row { grid-template-columns:minmax(0,1fr) minmax(0,1fr) 83px 95px 16px;gap:11px; }
  .recent-time {display:none;}
}
@container desk (max-width:660px) {
  .send-desk {grid-template-columns:minmax(0,1fr);}
  .devices-section { min-height:0;border:0;border-bottom:1px solid var(--color-border); }
  .device-table { max-height:162px; }
  .composer { min-height:265px; }
  .recent-row { grid-template-columns:minmax(0,1fr) 76px 96px; }
  .recent-target,.row-arrow { display:none; }
  .mode button,.mode:lang(en) button { padding-inline:9px;min-width:108px; }
  .page-header { gap:14px; }
  .send-actions {flex-wrap:wrap;}
}
@container desk (max-width:445px) {
  .recent-row {grid-template-columns:minmax(0,1fr) auto;} .recent-size {display:none;}
  .recent-table { padding-inline:12px; }
  .section-header {flex-wrap:wrap;} .device-row {padding-block:5px;}
}
@media (prefers-reduced-motion:no-preference) {
  .device-row,.drop-zone,.mode button,.choose-files,.device-check,.recent-row {transition:color var(--transition-fast),background-color var(--transition-fast),border-color var(--transition-fast);}
  .mode::before { transition:transform var(--transition-spring); }
  .device-row .device-art,.row-arrow,.desk-all svg {transition:transform var(--transition-spring),color var(--transition-fast);}
  .device-row:hover .device-art {transform:translateY(-2px) rotate(-3deg);}
  .device-row--selected .device-check svg {animation:tap-in .24s ease-out both;}
  .pair-orbit::after {animation:pair-wave 2.5s ease-out 3;}
  .desk-all:hover svg {transform:translateX(3px);}
  .recent-row:hover .row-arrow {color:var(--color-brand-primary);transform:translate(1px,-2px);}
  .surface-enter-active,.surface-leave-active,.file-enter-active,.file-leave-active,
  .invite-enter-active,.invite-leave-active { transition:transform var(--transition-spring),opacity var(--transition-normal); }
  .surface-enter-from,.file-enter-from,.invite-enter-from {transform:translateY(7px);opacity:0;}
  .surface-leave-to,.file-leave-to,.invite-leave-to {transform:translateY(-4px);opacity:0;}
  .file-move,.invite-move {transition:transform var(--transition-spring);}
}
@keyframes tap-in {from{transform:scale(.48);opacity:0;}to{transform:scale(1);opacity:1;}}
@keyframes pair-wave {0%{transform:scale(.85);opacity:1;}100%{transform:scale(1.34);opacity:0;}}
</style>
