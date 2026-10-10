<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, inject } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  Radar,
  UploadCloud,
  Check,
  X,
  FileText,
  FileImage,
  FileArchive,
  Smartphone,
  Laptop,
  Monitor,
  Tablet,
  Loader,
} from "lucide-vue-next";
import { useDevicesStore } from "@/stores/devices";
import { useAppStore } from "@/stores/app";
import { useSettingsStore } from "@/stores/settings";
import { useTransfersStore } from "@/stores/transfers";
import { getFileMetadata, isTauri, pickFiles } from "@/services/tauri";
import { formatRelativeTime, formatBytes } from "@/utils/format";
import { openConnectPanelKey } from "@/composables/useConnectPanel";
import type { Device } from "@/types";
import { useLocale } from "@/i18n";
import { elasticPop, useListEnter } from "@/utils/motion";
import EmptyState from "@/components/ui/EmptyState.vue";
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

let unlistenNativeDrop: UnlistenFn | null = null;

onMounted(async () => {
  void devicesStore.fetchDevices();
  if (!isTauri()) return;

  unlistenNativeDrop = await getCurrentWindow().onDragDropEvent((event) => {
    if (event.payload.type === "enter" || event.payload.type === "over") {
      isDragging.value = true;
    } else if (event.payload.type === "leave") {
      isDragging.value = false;
    } else {
      isDragging.value = false;
      void addPendingFilesFromPaths(event.payload.paths);
    }
  });
});

onUnmounted(() => {
  unlistenNativeDrop?.();
  window.removeEventListener("keydown", onGlobalKeydown);
});

// audit-26 (partial): Ctrl/Cmd+Enter fires the primary send action when the
// composer is in a sendable state — the one shortcut this screen truly needs.
function canSend(): boolean {
  return (
    sendStatus.value === "idle" &&
    pendingFiles.value.length > 0 &&
    selectedDevice.value != null &&
    selectedDevice.value.approved
  );
}

function onGlobalKeydown(event: KeyboardEvent) {
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter" && canSend()) {
    event.preventDefault();
    void handleSend();
  }
}

onMounted(() => window.addEventListener("keydown", onGlobalKeydown));

// Pending files - in Tauri mode these hold real file paths
const pendingFiles = computed(() => transfersStore.pendingFiles);

// Send state
const sendStatus = ref<"idle" | "waiting" | "sending" | "requested" | "error">("idle");
const sendError = ref<string | null>(null);
// audit-14: remember the pending invitation so it can be withdrawn here
// instead of forcing a detour to the transfer center.
const lastRequestedTransferId = ref<string | null>(null);
const canWithdrawRequest = computed(
  () => sendStatus.value === "requested" && lastRequestedTransferId.value != null
);

async function withdrawRequest() {
  const id = lastRequestedTransferId.value;
  if (!id) return;
  await transfersStore.cancelTransfer(id);
  lastRequestedTransferId.value = null;
  sendStatus.value = "idle";
  appStore.pushToast("info", t("home.requestWithdrawn"));
}

// Drag state
const isDragging = ref(false);

// Display row shape for the 最近传输 list
interface RecentTransferRow {
  id: string;
  fileName: string;
  fileCount: number;
  route: string;
  time: string;
  size: string;
  status: string;
}

function peerName(id: string): string {
  if (id === "local") return t("device.thisDevice");
  return devicesStore.devices.find((d) => d.id === id)?.name ?? id;
}

function statusLabel(status: string): string {
  const map: Record<string, string> = {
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
      route: `${peerName(transfer.sourceDeviceId)} → ${peerName(transfer.targetDeviceId)}`,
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

function getDeviceIcon(device: Device) {
  switch (device.deviceType) {
    case "phone":
      return Smartphone;
    case "laptop":
      return Laptop;
    case "tablet":
      return Tablet;
    default:
      return Monitor;
  }
}

function getFileIcon(name: string) {
  if (/\.(png|jpg|jpeg|gif|svg|webp|fig)$/i.test(name)) return FileImage;
  if (/\.(zip|rar|7z|tar|gz)$/i.test(name)) return FileArchive;
  return FileText;
}

function selectDevice(device: Device) {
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
  devicesStore.selectDevice(device.id);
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
    addPendingFiles(await pickFiles());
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
  transfersStore.addPendingFiles(filterOversized(files));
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
  const targetDevice = selectedDevice.value;
  if (pendingFiles.value.length === 0 || !targetDevice) return;

  sendStatus.value = "waiting";
  sendError.value = null;

  try {
    if (!targetDevice.approved) {
      throw new Error(t("home.deviceNotAuthorizedDescription", { name: targetDevice.name }));
    }
    if (!targetDevice.online) {
      throw new Error(t("home.deviceOfflineDescription", { name: targetDevice.name }));
    }

    // In Tauri mode, use real file paths
    if (isTauri()) {
      const filePaths = pendingFiles.value
        .map((f) => f.path)
        .filter((p): p is string => p != null);

      if (filePaths.length === 0) {
        throw new Error(t("home.noFilePaths"));
      }

      sendStatus.value = "sending";
      const result = await transfersStore.sendFiles(filePaths, targetDevice.id);
      lastRequestedTransferId.value = result.transferId;
      sendStatus.value = "requested";

      // The phone downloads only after its user accepts this invitation.
      transfersStore.clearPendingFiles();
      void transfersStore.fetchTransfers();
      appStore.pushToast(
        "success",
        t("home.receiveRequestSent"),
        t("home.confirmOnTarget", { name: targetDevice.name })
      );

      // The request is now visible in the transfer list; reset the composer.
      setTimeout(() => {
        sendStatus.value = "idle";
      }, 3000);
    } else {
      throw new Error(t("home.browserCannotRead"));
    }
  } catch (err: unknown) {
    sendStatus.value = "idle";
    sendError.value = getErrorMessage(err);
    appStore.pushToast("error", t("home.sendFailedTitle"), sendError.value);
  }
}

const sendBtnLabel = computed(() => {
  switch (sendStatus.value) {
    case "waiting":
      return t("home.waitingToReceive");
    case "sending":
      return t("home.sending");
    case "requested":
      return t("home.requestSent");
    default:
      return t("home.sendCount", { count: pendingFiles.value.length });
  }
});
</script>

<template>
  <div class="home-page">
    <!-- Title Section -->
    <header class="page-header">
      <div class="header-left">
        <h1 class="page-title">{{ t("home.title") }}</h1>
        <p class="page-subtitle">{{ t("home.subtitle") }}</p>
      </div>
      <a class="header-link" href="#" @click.prevent="openConnectPanel">{{ t("home.connectionAddress") }}</a>
    </header>

    <!-- Content Card -->
    <div class="content-card">
      <!-- Nearby Devices -->
      <section class="devices-section">
        <div class="section-header">
          <Radar :size="16" class="section-icon" />
          <span class="section-title">{{ t("home.nearbyDevices") }}</span>
        </div>

        <div class="device-table">
          <div class="device-row device-row--header">
            <span></span>
            <span>{{ t("home.deviceName") }}</span>
            <span>{{ t("home.platform") }}</span>
            <span>{{ t("home.status") }}</span>
          </div>
          <div
            v-for="device in devicesStore.devices"
            :key="device.id"
            class="device-row"
            role="button"
            tabindex="0"
            :aria-pressed="devicesStore.selectedDeviceId === device.id"
            :aria-label="device.name"
            :class="{
              'device-row--selected': devicesStore.selectedDeviceId === device.id,
              'device-row--offline': !device.online,
              'device-row--unapproved': !device.approved,
            }"
            @click="selectDevice(device)"
            @keydown.enter.prevent="selectDevice(device)"
            @keydown.space.prevent="selectDevice(device)"
          >
            <span class="device-check">
              <Check
                v-if="devicesStore.selectedDeviceId === device.id"
                :size="14"
              />
            </span>
            <span class="device-name">
              <component :is="getDeviceIcon(device)" :size="15" class="device-type-icon" />
              {{ device.name }}
            </span>
            <span class="device-platform">{{ device.platform }}</span>
            <span class="device-status">
              <span
                class="status-dot"
                :class="device.online && device.approved ? 'status-dot--online' : 'status-dot--offline'"
              ></span>
              {{ !device.approved ? t("home.unapproved") : device.online ? t("home.online") : t("home.offline") }}
            </span>
          </div>
          <!-- audit-1: guide first-time users instead of rendering a bare table -->
          <EmptyState
            v-if="devicesStore.devices.length === 0"
            :loading="devicesStore.isLoading"
            :title="devicesStore.isLoading ? t('home.nearbyDevices') : t('home.noDevicesTitle')"
            :description="devicesStore.isLoading ? undefined : t('home.noDevicesDesc')"
            class="devices-empty"
          >
            <template #icon><Radar :size="22" /></template>
            <template #action>
              <AppButton variant="primary" @click="openConnectPanel">
                {{ t("app.connectDevice") }}
              </AppButton>
            </template>
          </EmptyState>
        </div>
      </section>

      <!-- File Drop Zone (audit-27: the whole zone is now clickable) -->
      <section
        ref="dropZoneRef"
        class="drop-zone"
        :class="{ 'drop-zone--active': isDragging }"
        role="button"
        tabindex="0"
        :aria-label="t('home.chooseFile')"
        @click="openFilePicker"
        @keydown.enter.prevent="openFilePicker"
        @keydown.space.prevent="openFilePicker"
        @dragenter="onDragEnter"
        @dragover="onDragOver"
        @dragleave="onDragLeave"
        @drop="onDrop"
      >
        <UploadCloud :size="32" class="drop-zone-icon" />
        <p class="drop-zone-text">
          {{ t("home.dropTo") }}
          <strong>{{ selectedDevice?.name ?? t("home.noDeviceSelected") }}</strong>
        </p>
        <p class="drop-zone-hint">{{ t("home.supportedFiles") }}</p>
        <button class="drop-zone-link" @click.stop="openFilePicker">{{ t("home.chooseFile") }}</button>
      </section>

      <!-- File Tray -->
      <section v-if="pendingFiles.length > 0" class="file-tray">
        <div class="file-tray-header">
          <span class="file-tray-title">{{ t("home.pendingFiles") }}</span>
          <span class="file-tray-count">{{ pendingFiles.length }}</span>
        </div>
        <div class="file-list">
          <div v-for="file in pendingFiles" :key="file.id" class="file-item">
            <component :is="getFileIcon(file.name)" :size="16" class="file-icon" />
            <span class="file-name">{{ file.name }}</span>
            <span class="file-size">{{ formatSize(file.size) }}</span>
            <!-- audit-8: the "preview" eye button was an unfinished stub that
                 only toasted "under development"; it is hidden until real
                 preview support ships. -->
            <button class="file-action file-action--remove" :title="t('home.remove')" @click="removePendingFile(file.id)">
              <X :size="14" />
            </button>
          </div>
        </div>
        <p v-if="sendError" class="send-error">{{ sendError }}</p>
        <div class="send-actions">
          <button
            class="send-btn"
            :class="{
              'send-btn--sending': sendStatus === 'waiting' || sendStatus === 'sending',
              'send-btn--done': sendStatus === 'requested',
            }"
            :disabled="sendStatus !== 'idle' || !selectedDevice || !selectedDevice.approved"
            @click="handleSend"
          >
            <Loader v-if="sendStatus === 'waiting' || sendStatus === 'sending'" :size="14" class="spin" />
            {{ sendBtnLabel }}
          </button>
          <!-- audit-14: withdraw the pending invitation without leaving Home -->
          <button
            v-if="canWithdrawRequest"
            class="withdraw-btn"
            type="button"
            @click="withdrawRequest"
          >
            {{ t("home.withdrawRequest") }}
          </button>
        </div>
      </section>

      <!-- Divider -->
      <hr class="divider" />

      <!-- Recent Transfers -->
      <section class="recent-section">
        <div class="section-header">
          <span class="section-title">{{ t("home.recentTransfers") }}</span>
        </div>
        <!-- This section is hydrated from the transfer store, which only
             resolves on the desktop shell: show placeholder rows instead of
             claiming "no transfers" before the first fetch lands. -->
        <div v-if="transfersStore.isLoading" class="recent-table recent-table--skeleton" aria-busy="true">
          <div v-for="row in 2" :key="row" class="recent-row recent-row--skeleton" aria-hidden="true">
            <Skeleton width="100%" height="10px" />
            <Skeleton width="100%" height="10px" />
            <Skeleton width="70%" height="10px" />
            <Skeleton width="70%" height="10px" />
            <Skeleton width="50%" height="18px" />
          </div>
          <span class="recent-sr">{{ t("home.noTransfers") }}</span>
        </div>
        <div v-else ref="recentTableRef" class="recent-table">
          <div class="recent-row recent-row--header">
            <span>{{ t("home.fileName") }}</span>
            <span>{{ t("home.sourceTarget") }}</span>
            <span>{{ t("home.time") }}</span>
            <span>{{ t("home.size") }}</span>
            <span>{{ t("home.status") }}</span>
          </div>
          <div v-for="item in recentTransfers" :key="item.id" class="recent-row">
            <span class="recent-filename">
              {{ item.fileName }}
              <!-- audit-23: surface batch transfers instead of showing only the first name -->
              <span v-if="item.fileCount > 1" class="more-files">{{ t("home.moreFiles", { count: item.fileCount }) }}</span>
            </span>
            <span class="recent-target">{{ item.route }}</span>
            <span class="recent-time">{{ item.time }}</span>
            <span class="recent-size">{{ item.size }}</span>
            <span class="recent-status">
              <span class="badge" :class="statusBadgeClass(item.status)">
                {{ statusLabel(item.status) }}
              </span>
            </span>
          </div>
          <div v-if="recentTransfers.length === 0" class="recent-empty">
            {{ t("home.noTransfers") }}
          </div>
        </div>
      </section>
    </div>

    <!-- Hidden file input for file selection -->
    <input
      ref="fileInputRef"
      type="file"
      multiple
      style="display: none"
      @change="onFileInputChange"
    />
  </div>
</template>

<style scoped>
.home-page {
  padding: 32px;
  max-width: var(--content-max-width);
  margin: 0 auto;
}

.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  margin-bottom: 24px;
}

.page-title {
  font-size: var(--text-2xl);
  font-weight: var(--weight-semibold);
  color: var(--color-text-primary);
  margin: 0 0 4px;
  line-height: var(--leading-tight);
}

.page-subtitle {
  font-size: var(--text-base);
  color: var(--color-text-secondary);
  margin: 0;
}

.header-link {
  font-size: var(--text-sm);
  color: var(--color-text-brand);
  text-decoration: none;
  white-space: nowrap;
  margin-top: 4px;
}

.header-link:hover {
  text-decoration: underline;
}

.content-card {
  background: var(--color-surface-card);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-card);
  padding: 24px;
}

/* Devices Section */
.section-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}

.section-icon {
  color: var(--color-brand-primary);
}

.section-title {
  font-size: var(--text-base);
  font-weight: var(--weight-semibold);
  color: var(--color-text-primary);
}

.device-table {
  margin-bottom: 24px;
}

.device-row {
  display: grid;
  grid-template-columns: 28px 1fr 88px 100px;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background var(--transition-fast);
  border-left: 3px solid transparent;
}

.device-row:hover {
  background: var(--color-hover);
}

.device-row--header {
  font-size: var(--text-xs);
  font-weight: var(--weight-medium);
  color: var(--color-text-tertiary);
  text-transform: uppercase;
  letter-spacing: 0.02em;
  cursor: default;
  border-left: none;
}

.device-row--header:hover {
  background: transparent;
}

.device-row--selected {
  background: var(--color-selected);
  border-left-color: var(--color-brand-primary);
}

.device-row--offline {
  opacity: 0.55;
  cursor: not-allowed;
}

.device-row--unapproved {
  opacity: 0.7;
  cursor: not-allowed;
}

.device-check {
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-brand-primary);
}

.device-name {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: var(--text-base);
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
}

.device-type-icon {
  color: var(--color-text-tertiary);
  flex-shrink: 0;
}

.device-platform {
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
  text-transform: capitalize;
}

.device-status {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
}

.status-dot {
  width: 7px;
  height: 7px;
  border-radius: var(--radius-full);
}

.status-dot--online {
  background: var(--color-state-success);
}

.status-dot--offline {
  background: var(--color-text-tertiary);
}


/* Drop Zone */
.drop-zone {
  border: 2px dashed var(--color-border-strong);
  border-radius: var(--radius-lg);
  padding: 40px 24px;
  text-align: center;
  transition: all var(--transition-normal);
  margin-bottom: 24px;
}

.drop-zone--active {
  border-color: var(--color-brand-primary);
  background: var(--color-selected);
}

.drop-zone-icon {
  color: var(--color-text-tertiary);
  margin-bottom: 12px;
}

.drop-zone--active .drop-zone-icon {
  color: var(--color-brand-primary);
}

.drop-zone-text {
  font-size: var(--text-base);
  color: var(--color-text-primary);
  margin: 0 0 4px;
}

.drop-zone-hint {
  font-size: var(--text-sm);
  color: var(--color-text-tertiary);
  margin: 0 0 12px;
}

.drop-zone-link {
  font-size: var(--text-sm);
  color: var(--color-text-brand);
  text-decoration: none;
  background: none;
  border: none;
  cursor: pointer;
  padding: 0;
}

.drop-zone-link:hover {
  text-decoration: underline;
}

/* File Tray */
.file-tray {
  margin-bottom: 24px;
}

.file-tray-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 12px;
}

.file-tray-title {
  font-size: var(--text-base);
  font-weight: var(--weight-semibold);
  color: var(--color-text-primary);
}

.file-tray-count {
  font-size: var(--text-xs);
  font-weight: var(--weight-medium);
  color: var(--color-text-inverse);
  background: var(--color-brand-primary);
  border-radius: var(--radius-full);
  padding: 1px 7px;
  line-height: 1.5;
}

.file-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-bottom: 16px;
}

.file-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-radius: var(--radius-md);
  background: var(--color-surface-inset);
}

.file-icon {
  color: var(--color-text-tertiary);
  flex-shrink: 0;
}

.file-name {
  flex: 1;
  font-size: var(--text-sm);
  color: var(--color-text-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-size {
  font-size: var(--text-xs);
  color: var(--color-text-tertiary);
  font-family: var(--font-mono);
  white-space: nowrap;
}

.file-action {
  display: flex;
  align-items: center;
  justify-content: center;
  /* Fluent icon-button minimum hit target (platform-layout-alignment §2). */
  width: 28px;
  height: 28px;
  border: none;
  background: transparent;
  border-radius: var(--radius-sm);
  color: var(--color-text-tertiary);
  cursor: pointer;
  transition: all var(--transition-fast);
}

.file-action:hover {
  background: var(--color-hover);
  color: var(--color-text-primary);
}

.file-action--remove:hover {
  color: var(--color-state-error);
  background: var(--color-state-error-soft);
}

.send-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  width: 100%;
  padding: 10px 16px;
  border: none;
  border-radius: var(--radius-md);
  background: var(--color-brand-primary);
  color: var(--color-text-inverse);
  font-size: var(--text-base);
  font-weight: var(--weight-medium);
  cursor: pointer;
  transition: background var(--transition-fast);
}

.send-btn:hover {
  background: var(--color-brand-primary-hover);
}

.send-btn:active {
  background: var(--color-brand-primary-active);
}

.send-btn:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.send-btn--sending {
  background: var(--color-state-warning);
}

.send-btn--done {
  background: var(--color-state-success);
}

.send-btn .spin {
  animation: spin 1s linear infinite;
}

.send-error {
  margin: 0 0 10px;
  font-size: var(--text-sm);
  color: var(--color-state-error);
}

@keyframes spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

/* Divider */
.divider {
  border: none;
  border-top: 1px solid var(--color-border);
  margin: 24px 0;
}

/* Recent Transfers */
.recent-table {
  font-size: var(--text-sm);
}

.recent-row {
  display: grid;
  grid-template-columns: 1.5fr 1.2fr 72px 72px 72px;
  align-items: center;
  gap: 8px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
}

.recent-row:hover {
  background: var(--color-hover);
}

.recent-row--header {
  font-size: var(--text-xs);
  font-weight: var(--weight-medium);
  color: var(--color-text-tertiary);
}

.recent-row--header:hover {
  background: transparent;
}

.recent-filename {
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.more-files {
  margin-left: 6px;
  padding: 1px 7px;
  border-radius: var(--radius-full);
  background: var(--color-surface-inset);
  color: var(--color-text-tertiary);
  font-size: var(--text-xs);
  font-weight: var(--weight-normal);
}

.devices-empty { border: none; }

.send-actions { display: flex; gap: 10px; }

.withdraw-btn {
  flex-shrink: 0;
  padding: 10px 16px;
  border: 1px solid var(--color-state-error);
  border-radius: var(--radius-md);
  background: transparent;
  color: var(--color-state-error);
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
  cursor: pointer;
  transition: background var(--transition-fast);
}
.withdraw-btn:hover { background: var(--color-state-error-soft); }

.drop-zone { cursor: pointer; }
.drop-zone:focus-visible {
  outline: 2px solid var(--color-brand-primary);
  outline-offset: 2px;
}

.recent-target {
  color: var(--color-text-secondary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.recent-time,
.recent-size {
  color: var(--color-text-tertiary);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
}

.badge {
  display: inline-flex;
  align-items: center;
  padding: 2px 8px;
  border-radius: var(--radius-full);
  font-size: var(--text-xs);
  font-weight: var(--weight-medium);
}

.badge--success {
  background: var(--color-state-success-soft);
  color: var(--color-state-success);
}

.badge--error {
  background: var(--color-state-error-soft);
  color: var(--color-state-error);
}

.badge--warning {
  background: var(--color-state-warning-soft);
  color: var(--color-state-warning);
}

.badge--neutral {
  background: var(--color-surface-inset);
  color: var(--color-text-secondary);
}

.recent-row--skeleton {
  align-items: center;
  border-bottom: 1px solid var(--color-border);
}

/* Visually hidden: screen readers still hear which section is loading. */
.recent-sr {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

.recent-empty {
  padding: 20px 12px;
  text-align: center;
  font-size: var(--text-sm);
  color: var(--color-text-tertiary);
}
</style>
