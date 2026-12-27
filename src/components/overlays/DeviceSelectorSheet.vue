<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { X, Check, Radar } from "lucide-vue-next";
import { platformLabel } from "@/utils/format";
import AppDialog from "@/components/ui/AppDialog.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
import EmptyState from "@/components/ui/EmptyState.vue";
import { useDevicesStore } from "@/stores/devices";
import { useAppStore } from "@/stores/app";
import { useLocale } from "@/i18n";
import type { Device } from "@/types";

const props=defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  close: [];
  select: [deviceId: string];
}>();

const devicesStore = useDevicesStore();
const appStore = useAppStore();
const { t } = useLocale();
const devices = computed(() => devicesStore.devices);
const selectedDeviceId = computed(() => devicesStore.selectedDeviceId);
const offset = ref(0);
let origin=0;
function begin(event:PointerEvent) {
  if (event.button!==0) return;
  (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  origin=event.clientY;
}
function drag(event:PointerEvent) {
  if (!(event.currentTarget as HTMLElement).hasPointerCapture(event.pointerId)) return;
  offset.value=Math.max(0,event.clientY-origin);
}
function drop() {
  if(offset.value>72) emit("close");
  offset.value=0;
}
watch(()=>props.visible,()=>{offset.value=0;});

function getDeviceMeta(device: Device): string {
  const platform = platformLabel(device.platform);
  const status = device.online ? t("device.online") : t("device.offline");
  return `${platform} · ${status}`;
}

function handleSelect(device: Device) {
  if (!device.online || !device.approved) {
    appStore.pushToast("warning", t("device.offlineTitle"), t("device.offlineSendDescription", { name: device.name }));
    return;
  }
  emit("select", device.id);
  emit("close");
}
</script>

<template>
  <AppDialog :open="visible" variant="sheet-bottom" labelled-by="pick-title" @close="emit('close')">
      <div class="sheet" :style="{transform:'translateY('+offset+'px)'}">
        <div class="grip" aria-hidden="true" @pointerdown="begin" @pointermove="drag" @pointerup="drop" @pointercancel="offset=0"><i/></div>
        <div class="sheet-header">
          <span class="sheet-title" id="pick-title">{{ t("device.selectTitle") }}</span>
          <button class="close-btn" type="button" :aria-label="t('common.close')" @click="emit('close')">
            <X :size="16" />
          </button>
        </div>
        <div class="device-list">
          <EmptyState
            v-if="devices.length === 0"
            class="sheet-empty"
            :loading="devicesStore.isLoading"
            :title="devicesStore.isLoading ? t('device.selectTitle') : t('device.noDevices')"
          >
            <template #icon><Radar :size="20" /></template>
          </EmptyState>
          <button
            v-for="device in devices"
            :key="device.id" type="button" :aria-pressed="device.id===selectedDeviceId"
            class="device-item"
            :class="{ selected: device.id === selectedDeviceId, offline: !device.online }"
            :disabled="!device.online || !device.approved"
            @click="handleSelect(device)"
          >
            <div class="device-icon">
              <DeviceArt :type="device.deviceType" :platform="device.platform" :offline="!device.online" />
            </div>
            <div class="device-info">
              <span class="device-name">{{ device.name }}</span>
              <span class="device-meta">{{ getDeviceMeta(device) }}</span>
            </div>
            <Check
              v-if="device.id === selectedDeviceId"
              :size="16"
              class="check-icon"
            />
          </button>
        </div>
      </div>
  </AppDialog>
</template>

<style scoped>
.sheet {max-height: min(74dvh,590px);box-sizing:border-box;display:flex;flex-direction:column;
  padding:0 16px calc(18px + env(safe-area-inset-bottom));background:var(--color-surface-card);}
.grip {height:26px;display:grid;place-items:center;touch-action:none;cursor:grab;flex:none;user-select:none;}
.grip i {width:36px;height:4px;border-radius:4px;background:var(--color-border-strong);}
@media(min-width:681px){.grip{display:none;}.sheet{padding-top:14px;max-height:min(450px,calc(100dvh - 64px));}}
.sheet-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 9px;
}

.sheet-title {
  font-size: var(--text-md);
  font-weight: var(--weight-semibold);
  color: var(--color-text-primary);
}

.close-btn {
  width: 36px;
  height: 36px;
  border-radius: var(--radius-full);
  border: none;
  background: var(--color-surface-inset);
  color: var(--color-text-secondary);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background var(--transition-fast);
}

.close-btn:hover {
  background: var(--color-active);
}

.device-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  overflow-y: auto;
  flex: 1;
}

.sheet-empty {
  margin: 16px;
}

.device-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: var(--radius-md);
  border: none;
  background: transparent;
  cursor: pointer;
  text-align: left;
  width: 100%;
  transition: background var(--transition-fast);
  border-left: 3px solid transparent;
}

.device-item:hover {
  background: var(--color-hover);
}

.device-item.selected {
  background: var(--color-brand-primary-soft);
  border-left-color: var(--color-brand-primary);
}

.device-item.offline {
  opacity: 0.5;
  cursor: not-allowed;
}

.device-item:disabled {
  pointer-events: none;
}

.device-icon {
  width: 40px;
  height: 40px;
  border-radius: var(--radius-full);
  background: var(--color-surface-inset);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-text-secondary);
  flex-shrink: 0;
}

.device-item.selected .device-icon {
  background: var(--color-brand-primary-soft);
  color: var(--color-brand-primary);
}

.device-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.device-name {
  font-size: var(--text-base);
  font-weight: var(--weight-medium);
  color: var(--color-text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.device-meta {
  font-size: var(--text-xs);
  color: var(--color-text-secondary);
}

.check-icon {
  color: var(--color-state-success);
  flex-shrink: 0;
}

.device-list .device-item {flex-shrink:0;}
.device-list {overscroll-behavior:contain;}
.device-icon .device-art { width:38px; height:38px; }
.device-item .device-icon {background:transparent;}
</style>
