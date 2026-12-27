<script setup lang="ts">
import { ref, shallowRef, computed, onBeforeUnmount, onDeactivated, watch } from "vue";
import { storeToRefs } from "pinia";
import {
  ChevronRight,
  X, Plus, Send, ArrowRight, ArrowRightLeft, FolderPlus, ChevronDown,
  CheckCircle,
  Loader,
  RefreshCw,
  AlertCircle,
} from "lucide-vue-next";
import { useDevicesStore } from "@/stores/devices";
import { useSettingsStore } from "@/stores/settings";
import { useBrowserSend } from "@/composables/useBrowserSend";
import { useAppStore } from "@/stores/app";
import { useRoute, useRouter } from "vue-router";
import ParcelArt from "@/components/common/ParcelArt.vue";
import FileMark from "@/components/common/FileMark.vue";
import { browserProfile } from "@/utils/deviceProfile";
import { UploadBatch, batchBusy, type BatchView } from "@/services/uploadBatch";
import DeviceArt from "@/components/common/DeviceArt.vue";
import { requiresRelay } from "@/utils/deviceProfile";
import { formatBytes, formatSpeed, formatRemaining, platformLabel } from "@/utils/format";
import DeviceSelectorSheet from "@/components/overlays/DeviceSelectorSheet.vue";
import { useMobileSessionStore } from "@/stores/mobileSession";
import type { Device } from "@/types";
import { useLocale } from "@/i18n";

const devicesStore = useDevicesStore();
const settingsStore = useSettingsStore();
const { t } = useLocale();
const sizeWarning = ref("");

const showDeviceSheet = ref(false);
defineOptions({ name: "MobileSendPage" });
const pinnedTarget = shallowRef<Device>();
const selectedDevice = computed(() => pinnedTarget.value ?? devicesStore.selectedDevice);
const state = shallowRef<BatchView>();
const phase = computed(() => state.value?.phase);
const isUploading = computed(() => batchBusy(phase.value));
const locked = computed(() => isUploading.value || phase.value === "interrupted");
const uploadComplete = computed(() => phase.value === "completed");
const uploadProgress = computed(() => state.value?.progress);
const stagedCount = computed(() => state.value?.statuses.filter(v => v === "staged" || v === "completed").length ?? 0);
const canRetry = computed(() => phase.value === "interrupted" &&
  !["expired", "changed", "fileUnavailable"].includes(state.value?.issue ?? ""));
const uploadError = computed(() => state.value?.issue ? t("batch.issue." + state.value.issue) : "");
const isRelay = ref(false);
const retryTitle = computed(() => {
  if (state.value?.issue === "confirm") return t("batch.check");
  return batch?.id ? t("batch.continue") : t("batch.tryAgain");
});
const progressLabel = computed(() => {
  if (phase.value === "uploading" && uploadProgress.value?.status === "retrying") return t("mobile.retryAuto");
  if (phase.value === "uploading") return t("batch.current", {
    index:(state.value?.index ?? 0) + 1, count:selectedFiles.value.length,
  });
  return t("batch." + phase.value);
});
let batch: UploadBatch | undefined;
let fileSerial = 0;

const mobileSession = useMobileSessionStore();
const { sessionToken, deviceId, isApproved } = storeToRefs(mobileSession);
const route = useRoute();
const router = useRouter();
const app = useAppStore();
const activeSend = useBrowserSend();
const lastSent = ref("");
function historyFor(id: string) {
  return {name:"mobile-transfers",query:{token:route.query.token,task:id || undefined}};
}
function announceBatch(phase: BatchView["phase"], id: string, count: number, relay: boolean) {
  const key = "sending";
  if (phase==="cancelled") {app.dismissNotice(key);return;}
  if (phase==="interrupted") {
    app.pushToast("warning",t(state.value?.issue==="paused"?"notice.paused":"notice.failed"),undefined,{
      key,action:{label:t("notice.manual"),run:()=>{void router.push({name:"mobile-send",query:{token:route.query.token}});}},
    });
    return;
  }
  if (!id || (phase!=="completed" && phase!=="uploading")) return;
  const done=phase==="completed";
  if (done) lastSent.value = id;
  app.pushToast(done?"success":"info",done ? (relay?t("notice.toRelay"):t("notice.complete",{count})) : t("notice.started",{count}),undefined,{
    key,action:{label:t(done?"notice.list":"notice.progress"),run:()=>{void router.push(historyFor(id));}},
  });
}
const self = browserProfile(navigator);
const peers = computed(() => devicesStore.devices.filter(d => d.approved && d.id !== deviceId.value));
const dragging = ref(false);
const sentTo = ref("");
let depth = 0;

// Real file input
const fileInputRef = ref<HTMLInputElement | null>(null);

interface SelectedFile {
  id: string;
  name: string;
  size: number;
  file: File;
  /** Blob URL preview for image files; revoked on removal/unmount. */
  previewUrl?: string;
}

const selectedFiles = ref<SelectedFile[]>([]);

const totalSize = computed(() =>
  selectedFiles.value.reduce((sum, f) => sum + f.size, 0)
);

const totalSizeLabel = computed(() => formatBytes(totalSize.value));

const isRelayTarget = computed(() => requiresRelay(selectedDevice.value?.id));

const successTitle = computed(() =>
  isRelay.value ? t("mobile.sendSuccessRelay") : t("mobile.sendSuccess")
);
const successHint = computed(() =>
  isRelay.value
    ? t("mobile.sendSuccessRelayDescription")
    : t("mobile.sendSuccessDescription"),
);

onDeactivated(() => {
  dragging.value = false;
  showDeviceSheet.value = false;
  depth = 0;
});

function releaseFiles() {
  for (const f of selectedFiles.value) dropPreview(f);
  selectedFiles.value = [];
}

function resetBatch() {
  batch?.dispose();
  batch = undefined;
  state.value = undefined;
  pinnedTarget.value = undefined;
  isRelay.value = false;
  lastSent.value = "";
  activeSend.value = undefined;
  app.dismissNotice("sending");
  sizeWarning.value = "";
}

// An outgoing batch belongs to a specific approved identity. It can survive
// a socket reconnect, never a new pairing or access revocation.
watch([sessionToken, deviceId, isApproved], ([token, id, approved], [prevToken, prevId]) => {
  if (!approved || (prevToken && token !== prevToken) || (prevId && id !== prevId) || (batch && !batch.ownsSession(token, id))) {
    showDeviceSheet.value = false;
    resetBatch();
    releaseFiles();
  }
});
onBeforeUnmount(() => {
  activeSend.value = undefined;
  batch?.dispose();
  for (const file of selectedFiles.value) {
    if (file.previewUrl) URL.revokeObjectURL(file.previewUrl);
  }
});

function triggerFileInput() {
  if (!locked.value && isApproved.value) fileInputRef.value?.click();
}

function onFileSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  if (locked.value || !input.files || input.files.length === 0) { input.value = ""; return; }

  addFiles(Array.from(input.files));
  input.value = "";
}

function addFiles(allFiles:File[]) {
  if (locked.value || !isApproved.value) return;
  const limit = settingsStore.maxFileSize;
  const rejected = limit > 0 ? allFiles.filter((f) => f.size > limit) : [];
  const accepted = limit > 0 ? allFiles.filter((f) => f.size <= limit) : allFiles;

  const newFiles: SelectedFile[] = accepted.map((file) => ({
    id: "file-" + (++fileSerial),
    name: file.name,
    size: file.size,
    file,
    // Blob preview for images so the phone shows a real thumbnail, not just
    // a generic icon.
    previewUrl: /\.(png|jpe?g|webp|gif|avif)$/i.test(file.name) ? URL.createObjectURL(file) : undefined,
  }));

  selectedFiles.value = [...selectedFiles.value, ...newFiles];
  // A successful previous send must never lock the composer. Selecting the
  // next batch is the explicit start of the next transfer.
  if (newFiles.length > 0) {
    resetBatch();
  }
  sizeWarning.value =
    rejected.length > 0
      ? t("mobile.skippedOversized", { count: rejected.length })
      : "";
}

function fileDrag(event: DragEvent) {
  return event.dataTransfer?.types.includes("Files");
}
function enter(event:DragEvent) {
  if (!fileDrag(event) || locked.value) return;
  depth++;
  dragging.value=true;
}
function leave() {
  depth = Math.max(0,depth-1);
  if (depth===0) dragging.value=false;
}
function drop(event:DragEvent) {
  depth = 0;
  dragging.value = false;
  if (locked.value || !event.dataTransfer) return;
  addFiles(Array.from(event.dataTransfer.files));
}

function dropPreview(file: SelectedFile) {
  if (file.previewUrl) {
    URL.revokeObjectURL(file.previewUrl);
    file.previewUrl = undefined;
  }
}

function formatElapsed(seconds: number): string {
  const safeSeconds = Math.max(0, Math.floor(seconds));
  const minutes = Math.floor(safeSeconds / 60);
  const remainder = safeSeconds % 60;
  return minutes > 0 ? `${minutes}m ${remainder}s` : `${remainder}s`;
}

function removeFile(id: string) {
  if (locked.value) return;
  const removed = selectedFiles.value.find((f) => f.id === id);
  if (removed?.previewUrl) URL.revokeObjectURL(removed.previewUrl);
  selectedFiles.value = selectedFiles.value.filter((f) => f.id !== id);
}

function handleDeviceSelect(deviceId: string) {
  if (!locked.value) {
    if (uploadComplete.value) resetBatch();
    devicesStore.selectDevice(deviceId);
  }
}

function getDeviceMeta(): string {
  const d = selectedDevice.value;
  if (!d) return t("mobile.selectTarget");
  const platform = platformLabel(d.platform);
  const status = d.online ? t("mobile.online") : t("mobile.offline");
  return `${platform} · ${status}`;
}

async function handleSend() {
  const token = sessionToken.value;
  const target = selectedDevice.value;
  if (!selectedFiles.value.length || isUploading.value || !isApproved.value ||
      !token || !target?.online || !target.approved || !deviceId.value) return;
  if (!batch) {
    const relay = isRelayTarget.value;
    const receipt = new UploadBatch(
      selectedFiles.value.map(f => f.file),
      {sourceId: deviceId.value, targetId: target.id, relay},
      token, view => {
        if (receipt !== batch) return;
        const previous = state.value?.phase;
        state.value = view;
        activeSend.value = receipt.id && !["completed","cancelled"].includes(view.phase)
          ? {id:receipt.id,view,cancel:handleCancel,resume:handleSend,canResume:canRetry.value} : undefined;
        if (previous !== view.phase) announceBatch(view.phase,receipt.id || "",selectedFiles.value.length,relay);
        if (view.phase === "completed") {
          releaseFiles();
          pinnedTarget.value = undefined;
          sizeWarning.value = "";
          batch = undefined;
          sentTo.value = target.name;
        }
      },
    );
    pinnedTarget.value = {...target};
    isRelay.value = relay;
    batch = receipt;
  }
  if (batch.ownsSession(token, deviceId.value)) await batch.start();
}

async function handleCancel() {
  const current = batch;
  if (!current || phase.value === "stopping" || phase.value === "verifying") return;
  if (["expired", "changed"].includes(state.value?.issue ?? "")) {
    resetBatch();
    releaseFiles();
    return;
  }
  await current.cancel();
  if (batch !== current || current.view.phase !== "cancelled") return;
  resetBatch();
}
</script>

<template>
  <div class="ln-page mobile-send-page">
    <header class="ln-top">
      <div><h1>{{t('mobile.sendTitle')}}</h1><p>{{t('client.directions')}}</p></div>
      <RouterLink class="ln-link history-link" :to="historyFor(activeSend?.id || '')">
        <ArrowRightLeft :size="16"/>{{t('client.statusTitle')}}<ChevronRight :size="14"/>
      </RouterLink>
    </header>

    <div class="client-desk">
      <aside>
        <div class="targets ln-panel">
          <h2 class="ln-title"><Send :size="17"/>{{t('client.peer')}}</h2>
          <button class="device-card" :disabled="!isApproved || locked" @click="showDeviceSheet=true">
            <DeviceArt :type="selectedDevice?.deviceType" :platform="selectedDevice?.platform" :offline="!selectedDevice?.online"/>
            <span class="device-card-info ln-grow">
              <strong class="device-card-name ln-trunc">{{selectedDevice?.name || t('mobile.selectDevice')}}</strong>
              <span class="device-card-meta ln-trunc">{{getDeviceMeta()}}</span>
            </span>
            <ChevronDown v-if="!locked" :size="18"/>
          </button>
          <div class="peer-list">
            <button v-for="peer in peers" :key="peer.id" :disabled="locked||!peer.online" class="peer ln-row"
              :aria-pressed="peer.id===selectedDevice?.id" @click="handleDeviceSelect(peer.id)">
              <DeviceArt :type="peer.deviceType" :platform="peer.platform" :offline="!peer.online"/>
              <span class="ln-grow">
                <strong class="ln-trunc">{{peer.name}}</strong>
                <span class="ln-sub ln-trunc">{{platformLabel(peer.platform)}} · {{t(peer.online?'home.online':'home.offline')}}</span>
              </span>
              <CheckCircle :size="17" v-if="peer.id===selectedDevice?.id"/>
              <span v-else class="radio"/>
            </button>
          </div>
          <div class="destination ln-row" v-if="selectedDevice">
            <span>{{t(isRelayTarget ? 'client.relayShort':'client.directShort')}}</span>
            <p>{{t(isRelayTarget ? 'client.relay':'client.direct')}}</p>
          </div>
          <div class="destination" v-else-if="peers.length"><p>{{t('client.noTarget')}}</p></div>
        </div>
        <div class="sender ln-row">
          <DeviceArt :type="self.deviceType" :platform="self.platform"/>
          <span class="ln-grow">
            <strong class="ln-trunc">{{t('client.self')}} · {{platformLabel(self.platform)}}</strong>
            <span class="ln-sub">{{t("client.saveProgress")}}</span>
          </span>
        </div>
      </aside>
      <section class="workarea" :class="{'has-files':selectedFiles.length,'is-dragging':dragging}"
        @dragenter.prevent="enter" @dragover.prevent @dragleave.prevent="leave" @drop.prevent="drop">
        <input ref="fileInputRef" type="file" :disabled="locked||!isApproved" multiple hidden @change="onFileSelected"/>
        <div v-if="!locked && !selectedFiles.length" class="file-drop-area ln-figure" :class="{sent:uploadComplete}">
          <ParcelArt :active="dragging" :sent="uploadComplete"/>
          <template v-if="uploadComplete">
            <h2 class="success-title" role="status">{{ successTitle }}</h2>
            <p class="drop-hint"><b>{{sentTo}}</b> · {{successHint}}</p>
          </template>
          <template v-else>
            <h2 class="drop-title">
              <span class="wide">{{t(dragging?'client.release':'client.drop')}}</span>
              <span class="compact">{{t("client.filePicker")}}</span>
            </h2>
            <p class="drop-hint">{{t("client.batch")}}</p>
          </template>
          <button class="select-file-btn" @click="triggerFileInput"><FolderPlus :size="18"/>{{t("mobile.chooseFiles")}}</button>
          <RouterLink v-if="uploadComplete" class="ln-link" :to="historyFor(lastSent)">
            {{t('client.goHistory')}}<ArrowRight :size="15"/>
          </RouterLink>
        </div>
        <p v-if="sizeWarning" class="warning-msg" role="alert">{{sizeWarning}}</p>
    <section v-if="locked" class="section upload-progress-card" aria-live="polite">
      <div class="upload-progress-header">
        <AlertCircle v-if="uploadError" :size="16" class="batch-warn"/>
        <Loader v-else :size="16" class="spin"/>
        <strong>{{ progressLabel }}</strong>
        <span class="batch-staged">{{ t("batch.ready", { count:stagedCount, total:selectedFiles.length }) }}</span>
      </div>
      <p v-if="uploadError" class="batch-error" role="alert">{{ uploadError }}</p>
      <template v-if="uploadProgress && phase !== 'verifying'">
        <div class="upload-progress-bar" role="progressbar" :aria-label="t('batch.bytes')"
          aria-valuemin="0" aria-valuemax="100" :aria-valuenow="Math.round(uploadProgress.progress)">
          <div class="upload-progress-fill" :style="{ width: Math.min(uploadProgress.progress, 100) + '%' }"/>
        </div>
        <div class="upload-progress-meta" aria-live="off">
          <b>{{ Math.floor(uploadProgress.progress) }}%</b>
          <span>{{ formatBytes(uploadProgress.transferredBytes) }} / {{ totalSizeLabel }}</span>
          <template v-if="phase === 'uploading' && uploadProgress.status !== 'retrying'">
            <span>{{ formatSpeed(uploadProgress.speedBytesPerSecond) }}</span>
            <span v-if="uploadProgress.remainingSeconds">{{ t("mobile.remainingStat") }} {{ formatRemaining(uploadProgress.remainingSeconds) }}</span>
            <span v-else>{{ t("mobile.elapsedStat") }} {{ formatElapsed(uploadProgress.elapsedSeconds) }}</span>
          </template>
        </div>
      </template>
      <p v-if="!uploadError || canRetry" class="batch-note">{{ phase === "verifying" ? t("batch.verifyHint") : t("batch.hold") }}</p>
    </section>

    <!-- Selected Files List -->
    <section v-if="selectedFiles.length > 0" class="section">
      <div class="files-header">
        <span class="files-count">{{ t("mobile.selectedCount", { count: selectedFiles.length }) }}</span>
        <span class="files-total">{{ t("mobile.totalFiles", { label: totalSizeLabel }) }}</span>
        <button v-if="!locked" type="button" class="batch-add ln-link" @click="triggerFileInput"><Plus :size="15"/>{{ t("batch.add") }}</button>
      </div>
      <div class="files-list">
        <div
          v-for="(file, index) in selectedFiles"
          :key="file.id"
          class="file-item"
        >
          <img v-if="file.previewUrl" :src="file.previewUrl" class="file-thumb" alt="" @error="dropPreview(file)"/>
          <FileMark v-else :name="file.name"/>
          <div class="file-info">
            <span class="file-name">{{ file.name }}</span>
            <span class="file-size">{{ formatBytes(file.size) }}</span>
          </div>
          <span v-if="locked" class="file-phase" :data-state="state?.statuses[index]">
            <CheckCircle v-if="state?.statuses[index] === 'staged'" :size="13"/>
            {{ t("batch.file." + state?.statuses[index]) }}
          </span>
          <button
            v-else
            type="button"
            class="file-remove-btn"
            :aria-label="t('batch.remove', { name:file.name })"
            @click="removeFile(file.id)"
          >
            <X :size="14" />
          </button>
        </div>
      </div>
    </section>

    <button v-if="selectedFiles.length && !locked" class="add-more wide" @click="triggerFileInput">
      <Plus :size="16"/>{{t(dragging?'client.release':'client.dragHint')}}
    </button>

    <div class="bottom-cta" v-if="!uploadComplete && selectedFiles.length">
      <button v-if="locked" type="button" class="send-btn send-btn--cancel"
        :class="{ 'compact-cancel': canRetry }" :disabled="phase === 'stopping' || phase === 'verifying'"
        @click="handleCancel">
        {{ phase === "verifying" ? t("batch.verifying") : phase === "stopping" ? t("batch.stopping") :
          (["expired","changed"].includes(state?.issue ?? "") ? t("batch.clear") : t("transfers.cancel")) }}
      </button>
      <button v-if="!locked || canRetry" type="button" class="send-btn"
        :disabled="!sessionToken || !isApproved || !selectedDevice?.online || !selectedDevice?.approved || !deviceId"
        @click="handleSend">
        <RefreshCw v-if="canRetry" :size="16"/><Send v-else :size="16"/>
        {{ canRetry ? retryTitle : (isRelayTarget ? t("batch.sendRelay", { count:selectedFiles.length }) :
          t("mobile.sendCount", { count: selectedFiles.length })) }}
      </button>
    </div>

      </section>
    </div>
    <RouterLink class="ln-link incoming-link" :to="{name:'mobile-help',query:{...route.query,topic:'receive'}}">
      {{t("client.receiveHelp")}}<ChevronRight :size="14"/>
    </RouterLink>

    <DeviceSelectorSheet
      :visible="showDeviceSheet"
      @close="showDeviceSheet = false"
      @select="handleDeviceSelect"
    />

    <!-- Incoming transfer approval is rendered once by MobileLayout. -->
  </div>
</template>

<style scoped>
.client-desk {display:grid;grid-template-columns:minmax(258px,32%) minmax(0,1fr);gap:20px;align-items:start;}
aside,.workarea {min-width:0;}
.targets {overflow:hidden;}
.targets h2 {padding:18px 20px;border-bottom:1px solid var(--color-border);}
.device-card,.compact,.incoming-link {display:none;}
.peer-list {display:grid;gap:4px;padding:10px;}
.peer,.device-card {padding:12px;border:1px solid transparent;border-radius:var(--radius-md);background:none;cursor:pointer;width:100%;min-width:0;text-align:left;color:var(--color-text-primary);}
.peer {min-height:70px;gap:12px;}
.peer strong,.device-card-name {font-size:var(--text-base);font-weight:var(--weight-semibold);margin-bottom:4px;}
.peer[aria-pressed=true] {background:var(--color-selected);border-color:color-mix(in srgb,var(--color-brand-primary) 40%,transparent);}
.peer[aria-pressed=true]>svg:last-child,.device-card>svg:last-child {color:var(--color-text-brand);}
.peer[aria-pressed=true]:disabled,.device-card:disabled {opacity:1;}
.peer .radio {border-radius:50%;width:16px;height:16px;border:1px solid var(--color-border-strong);}
.destination {padding:15px 18px;line-height:1.65;font-size:var(--text-sm);color:var(--color-text-secondary);border-top:1px solid var(--color-border);}
.destination>span {color:var(--color-text-brand);background:var(--color-brand-primary-soft);border-radius:var(--radius-sm);padding:2px 7px;white-space:nowrap;font-size:var(--text-xs);}
.sender {gap:13px;margin:18px 12px;}
.sender strong {font-weight:var(--weight-medium);font-size:var(--text-sm);margin-bottom:5px;}
.sender .device-art {width:42px;height:42px;}
.workarea {display:flex;flex-direction:column;position:relative;isolation:isolate;gap:12px;}
.file-drop-area {display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:415px;border:1px dashed color-mix(in srgb,var(--color-brand-primary) 44%,transparent);border-radius:var(--radius-lg);padding:27px 24px 35px;text-align:center;}
.file-drop-area .parcel {width:min(355px,88%);height:auto;margin:0 auto 8px;}
.file-drop-area h2 {font-size:clamp(20px,2vw,24px);margin:0 0 7px;line-height:1.35;letter-spacing:-.03em;}
.drop-hint {font-size:var(--text-base);line-height:1.7;color:var(--color-text-secondary);max-width:49ch;overflow-wrap:anywhere;}
.select-file-btn,.send-btn,.add-more {border:1px solid transparent;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:9px;min-height:44px;padding:10px 22px;border-radius:var(--radius-md);background:var(--color-brand-primary);color:var(--color-text-inverse,white);font-size:var(--text-base);font-weight:var(--weight-semibold);}
.select-file-btn {margin-top:22px;min-width:166px;}
.file-drop-area .ln-link {margin-top:11px;}
.file-drop-area.sent {background:radial-gradient(ellipse at 50% 10%,var(--color-state-success-soft),transparent 70%),var(--color-surface-card);border-style:solid;border-color:var(--color-border);}
.is-dragging .file-drop-area,.is-dragging .add-more {border-color:var(--color-brand-primary);background:var(--color-selected);}
.has-files {border:1px solid var(--color-border);background:var(--color-surface-card);border-radius:var(--radius-lg);box-shadow:var(--shadow-card);padding:20px 22px 0;}
.section {min-width:0;}
.warning-msg,.batch-error {color:var(--color-state-error);line-height:1.7;font-size:var(--text-sm);overflow-wrap:anywhere;}
.upload-progress-card {padding:17px 18px;background:var(--ln-tint);border-radius:var(--radius-md);}
.upload-progress-header,.upload-progress-meta,.files-header,.file-item,.bottom-cta {display:flex;align-items:center;gap:10px;}
.upload-progress-header,.upload-progress-meta,.files-header {flex-wrap:wrap;}
.upload-progress-header>svg {color:var(--color-text-brand);}
.upload-progress-header .batch-warn {color:var(--color-state-error);}
.batch-staged {margin-left:auto;font-variant-numeric:tabular-nums;font-size:var(--text-xs);color:var(--color-text-secondary);}
.batch-error {margin-top:10px;}
.upload-progress-bar {height:6px;border-radius:5px;background:var(--color-border);margin:15px 0 10px;overflow:hidden;}
.upload-progress-fill {height:100%;border-radius:inherit;background:linear-gradient(90deg,var(--color-brand-primary),var(--color-accent));}
.upload-progress-meta {gap:5px 12px;line-height:1.45;font-size:var(--text-sm);color:var(--color-text-secondary);font-variant-numeric:tabular-nums;}
.upload-progress-meta b {color:var(--color-text-brand);}
.batch-note {margin-top:10px;font-size:var(--text-sm);line-height:1.6;color:var(--color-text-secondary);}
.files-header {gap:5px 10px;min-height:40px;}
.files-count {font-weight:var(--weight-semibold);}
.files-total {font-size:var(--text-sm);color:var(--color-text-secondary);font-variant-numeric:tabular-nums;}
.batch-add {margin-left:auto;min-height:38px;}
.files-list {display:grid;}
.file-item {padding:11px 0;min-width:0;border-top:1px solid var(--color-border);}
.file-thumb,.file-mark {width:37px;height:37px;flex:none;object-fit:cover;border-radius:var(--radius-md);}
.file-info {flex:1;min-width:0;}
.file-name {display:block;line-height:1.6;overflow-wrap:anywhere;font-size:var(--text-base);font-weight:var(--weight-medium);}
.file-size {display:block;font-size:var(--text-xs);color:var(--color-text-secondary);margin-top:3px;}
.file-phase {display:flex;align-items:center;gap:4px;font-size:var(--text-xs);color:var(--color-text-secondary);text-align:right;max-width:34%;}
.file-phase[data-state=staged] {color:var(--ln-good);}
.file-phase[data-state=failed] {color:var(--color-state-error);}
.file-phase[data-state=uploading],.file-phase[data-state=retrying] {color:var(--color-text-brand);}
.file-remove-btn {display:grid;place-items:center;width:40px;height:40px;background:none;color:var(--color-text-secondary);border:0;border-radius:var(--radius-md);cursor:pointer;}
.file-remove-btn:hover {color:var(--color-state-error);background:var(--color-state-error-soft);}
.add-more {border:1px dashed var(--color-border-strong);background:var(--color-surface-page);font-size:var(--text-sm);font-weight:var(--weight-medium);color:var(--color-text-secondary);}
.bottom-cta {justify-content:flex-end;position:sticky;bottom:calc(var(--client-bar) + env(safe-area-inset-bottom));background:var(--color-surface-card);box-shadow:0 -10px 10px -12px #24304a40;padding:15px 0;border-radius:0 0 var(--radius-lg) var(--radius-lg);}
.send-btn {min-width:148px;}
.send-btn--cancel {background:var(--color-surface-card);border-color:var(--color-border-strong);color:var(--color-text-secondary);}
@media(hover:hover) {
 .select-file-btn:hover,.send-btn:not(.send-btn--cancel,:disabled):hover {background:var(--color-brand-primary-hover);}
 .peer:not([aria-pressed=true],:disabled):hover {background:var(--color-hover);}
}
@media(prefers-reduced-motion:no-preference) {
 .peer,.device-card,.select-file-btn,.send-btn,.add-more,.file-item {transition:transform var(--transition-spring),background var(--transition-fast),border-color var(--transition-fast);}
 .peer .device-art {transition:transform var(--transition-spring);}
 .peer[aria-pressed=true] .device-art {transform:translateY(-2px) scale(1.03);}
 .select-file-btn:active,.send-btn:active,.device-card:active {transform:scale(.976);}
 .upload-progress-fill {transition:width .25s ease-out;}
 .file-item,.upload-progress-card {animation:arrive .24s ease-out both;}
 .spin {animation:rotate 1s linear infinite;}
}
@keyframes arrive {from {transform:translateY(6px);opacity:.2;}to {transform:none;opacity:1;}}
@keyframes rotate {to {transform:rotate(360deg);}}
@container workspace (max-width:705px) {
 .client-desk {grid-template-columns:minmax(0,1fr);gap:16px;}
 .history-link,.peer-list,.sender,.targets h2,.wide {display:none;}
 .targets {box-shadow:none;}
 .compact {display:inline;}
 .device-card {display:flex;align-items:center;gap:12px;padding:13px 15px;}
 .device-card .device-art {width:49px;height:49px;}
 .device-card-info {display:block;}.device-card-name {font-size:16px;}
 .device-card-meta {font-size:var(--text-sm);color:var(--color-text-secondary);}
 .destination {padding:10px 14px;background:var(--ln-tint);}
 .file-drop-area {min-height:clamp(280px,42dvh,385px);padding:20px;}
 .file-drop-area .parcel {width:min(264px,85%);margin-bottom:6px;}
 .file-drop-area h2 {font-size:19px;}
 .drop-hint {font-size:var(--text-sm);}
 .select-file-btn {margin-top:18px;width:min(100%,251px);min-height:46px;font-size:15px;}
 .has-files {padding:12px 15px 0;gap:7px;}
 .files-header {padding-bottom:8px;}
 .bottom-cta {padding:12px 0;gap:8px;z-index:3;}
 .send-btn {flex:1;min-width:0;min-height:46px;padding-inline:10px;font-size:15px;}
 .send-btn.compact-cancel {flex:.5;min-width:76px;}
 .incoming-link {display:flex;justify-content:center;margin:11px auto 0;padding:12px;width:fit-content;}
 .upload-progress-card {padding:13px;}.upload-progress-meta {font-size:var(--text-xs);}
}
</style>
