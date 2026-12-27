<script setup lang="ts">
import { platformLabel } from "@/utils/format";
import { Send, QrCode, ShieldCheck, ShieldOff, ArrowRight, ChevronRight, Wifi, Search, X, Clock3 } from "lucide-vue-next";
import { computed, inject, onMounted, shallowRef, ref, watch } from "vue";
import { useRouter, useRoute } from "vue-router";
import { useTransfersStore } from "@/stores/transfers";
import { useAppStore } from "@/stores/app";
import { useSettingsStore } from "@/stores/settings";
import DeviceArt from "@/components/common/DeviceArt.vue";
import FileMark from "@/components/common/FileMark.vue";
import AppButton from "@/components/ui/AppButton.vue";
import Skeleton from "@/components/ui/Skeleton.vue";
import { openConnectPanelKey } from "@/composables/useConnectPanel";
import { useDevicesStore } from "@/stores/devices";
import DeviceAuthorizationActions from "@/components/devices/DeviceAuthorizationActions.vue";
import ConfirmDialog from "@/components/common/ConfirmDialog.vue";
import { formatRelativeTime, formatBytes } from "@/utils/format";
import type { Device } from "@/types";
import { useLocale } from "@/i18n";

const devicesStore = useDevicesStore();
const { t } = useLocale();
const pendingDeviceId = shallowRef<string | null>(null);
const actionError = shallowRef<string | null>(null);
// audit-12: forgetting a device requires re-pairing, so confirm first.
const forgetTarget = shallowRef<Device | null>(null);

onMounted(() => {
  void devicesStore.fetchDevices();
});

const lastSeenLabel = computed(() =>
  forgetTarget.value?.lastSeenAt
    ? formatRelativeTime(forgetTarget.value.lastSeenAt)
    : ""
);

async function approve(deviceId: string, trusted: boolean, expiryHours?: number) {
  pendingDeviceId.value = deviceId;
  actionError.value = null;
  const succeeded = await devicesStore.approveDevice(deviceId, trusted, trusted ? undefined : expiryHours ?? settings.authorizationExpiryHours);
  pendingDeviceId.value = null;
  if (!succeeded) {
    actionError.value = t("devices.authorizationFailed");
    return;
  }
  await devicesStore.fetchDevices();
}

function requestForget(device: Device) {
  forgetTarget.value = device;
}

async function confirmForget() {
  const device = forgetTarget.value;
  forgetTarget.value = null;
  if (!device) return;
  pendingDeviceId.value = device.id;
  actionError.value = null;
  const succeeded = await devicesStore.forgetDevice(device.id);
  pendingDeviceId.value = null;
  if (!succeeded) actionError.value = t("devices.actionFailed");
}

function formatApprovalExpiry(value: string): string {
  const parsed = /^\d+$/.test(value) ? Number(value)*(value.length<=10?1000:1) : Date.parse(value);
  if (Number.isNaN(parsed)) return value;
  const date = new Date(parsed);
  const diffMs = date.getTime() - Date.now();
  if (diffMs <= 0) return t("devices.expiresSoon");
  const days = Math.floor(diffMs / 86_400_000);
  if (days > 0) return t("devices.expiresInDays", { count: days });
  const hours = Math.ceil(diffMs / 3_600_000);
  if (hours > 0) return t("devices.expiresInHours", { count: hours });
  return date.toLocaleString();
}

async function reject(deviceId: string) {
  pendingDeviceId.value = deviceId;
  actionError.value = null;
  const device = devicesStore.pendingApprovals.find(item => item.id === deviceId);
  const succeeded = await devicesStore.rejectDevice(deviceId);
  if (succeeded && device) app.pushToast("info", t("notice.denied",{name:device.name}));
  pendingDeviceId.value = null;
  if (!succeeded) {
    actionError.value = t("devices.actionFailed");
    return;
  }
  await devicesStore.fetchDevices();
}

const app=useAppStore();
const settings=useSettingsStore();
const transfers=useTransfersStore();
const router=useRouter();
const connect=inject(openConnectPanelKey,()=>{});
const query=ref("");
const selectedId=ref("");
const route = useRoute();
const waiting = computed(() => new Set(devicesStore.pendingApprovals.map(item => item.id)));
let localChoice = "";
watch(() => route.query.device, id => {
  selectedId.value = typeof id === "string" ? id : devicesStore.currentPendingApproval?.id ?? "";
  actionError.value = null;
  if (id !== localChoice) query.value = "";
  localChoice = "";
}, {immediate:true});
const linkedDeviceMissing = computed(() => devicesStore.hasLoaded && selectedId.value &&
  !devicesStore.devices.some(d => d.id===selectedId.value));
function chooseDevice(id: string) {
  actionError.value = null;
  selectedId.value = id;
  localChoice = id;
  void router.replace({name:"devices",query:{device:id}});
}
const list=computed(()=>devicesStore.devices.filter(item=>
  [item.name,item.platform,item.ip].some(value=>value.toLowerCase().includes(query.value.trim().toLowerCase()))
).sort((a,b)=>Number(waiting.value.has(b.id))-Number(waiting.value.has(a.id))||Number(b.online)-Number(a.online)||Date.parse(b.lastSeenAt)-Date.parse(a.lastSeenAt)));
const chosen=computed(()=>linkedDeviceMissing.value ? undefined : list.value.find(d=>d.id===selectedId.value)??list.value[0]);
const online=computed(()=>devicesStore.devices.filter(d=>d.online&&d.approved).length);
const activity=computed(()=>transfers.transfers.filter(tx=>
  tx.sourceDeviceId===chosen.value?.id || tx.targetDeviceId===chosen.value?.id
).sort((a,b)=>Date.parse(b.createdAt)-Date.parse(a.createdAt)).slice(0,4));
function send(device: Device) {
  if (!device.online || !device.approved) return;
  devicesStore.selectDevice(device.id);
  void router.push({name:"home"});
}
</script>

<template>
  <div class="ln-page devices-page">
    <header class="ln-top">
      <div><h1>{{t('devices.title')}}</h1>
        <p>{{t('desk.countDevices',{count:devicesStore.devices.length})}} · {{t('flight.available',{count:online})}}</p>
      </div>
      <AppButton v-if="app.serverRunning" @click="connect"><QrCode :size="16"/>{{t('desk.connectNew')}}</AppButton>
      <AppButton v-else @click="app.startServer"><Wifi :size="16"/>{{t('app.startService')}}</AppButton>
    </header>
    <p v-if="actionError" class="ln-alert" role="alert">{{actionError}}</p>
    <p class="ln-alert" v-if="linkedDeviceMissing" role="status">{{t('notice.noLonger')}}</p>
    <div class="device-space">
      <section class="ln-panel directory">
        <header class="ln-head">
          <label class="ln-search">
            <Search :size="15"/><input v-model="query" :placeholder="t('flight.name')+' / IP'" :aria-label="t('flight.name')"/>
            <button type="button" v-if="query" @click="query=''" :aria-label="t('desk.searchReset')"><X :size="14"/></button>
          </label>
        </header>
        <div class="device-list">
          <template v-if="devicesStore.isLoading"><Skeleton v-for="i in 3" :key="i" width="100%" height="62px" /></template>
          <button v-for="item in list" :key="item.id" class="ln-row peer" type="button"
            :aria-pressed="chosen?.id===item.id" @click="chooseDevice(item.id)">
            <DeviceArt :type="item.deviceType" :platform="item.platform" :offline="!item.online"/>
            <span class="ln-grow">
              <strong class="ln-trunc">{{item.name}}</strong>
              <small class="ln-trunc">{{platformLabel(item.platform)}} · {{item.ip || t('home.offline')}}</small>
            </span>
            <span class="ln-pill warn" v-if="waiting.has(item.id)">{{ t("notice.review") }}</span>
            <span v-else class="peer-status" :class="{online:item.online}">{{t(item.online?'home.online':'home.offline')}}</span>
          </button>
          <div v-if="!devicesStore.isLoading && !list.length" class="ln-empty">
            <h2>{{t(query?'desk.searchNone':'desk.noPaired')}}</h2>
            <button type="button" v-if="query" class="ln-link" @click="query=''">{{t('desk.searchReset')}}</button>
          </div>
        </div>
        <div class="host-location ln-row">
          <DeviceArt type="desktop" :offline="!app.serverRunning" />
          <span class="ln-grow"><strong class="ln-trunc">{{t('flight.host')}}</strong>
            <small class="ln-trunc">{{app.networkName || t(app.serverRunning?'app.running':'app.stopped')}}</small>
          </span>
          <span class="dot" :class="{on:app.serverRunning}"/>
        </div>
      </section>
      <Transition name="ln-slide" mode="out-in">
        <div class="ln-panel peer-card" v-if="chosen" :key="chosen.id">
          <header class="ln-figure peer-overview">
            <DeviceArt :type="chosen.deviceType" :platform="chosen.platform" :offline="!chosen.online" />
            <div class="ln-grow">
              <h2 class="ln-trunc" :title="chosen.name">{{chosen.name}}</h2>
              <p class="ln-sub">{{platformLabel(chosen.platform)}} · {{chosen.ip}}</p>
              <span class="ln-pill" :class="chosen.approved?'good':'warn'">
                <ShieldCheck v-if="chosen.approved" :size="13"/><ShieldOff v-else :size="13"/>
                {{t(chosen.trusted?'devices.trusted':chosen.approved?'devices.allowedOnce':waiting.has(chosen.id)?'devices.pendingApproval':'notice.notApproved')}}
              </span>
            </div>
            <AppButton v-if="chosen.online && chosen.approved" @click="send(chosen)"><Send :size="15"/>{{t("desk.sendTo")}}</AppButton>
          </header>
          <section class="peer-section">
            <h3 class="ln-title"><ShieldCheck :size="16"/>{{t('notice.access')}}</h3>
            <p v-if="chosen.trusted || chosen.approved" class="ln-sub">{{t(chosen.trusted?'desk.trustTip':chosen.approvedUntil?'notice.timed':'desk.allowTip')}}</p>
            <p v-else class="ln-sub">{{t(waiting.has(chosen.id)?"setup.verify":"notice.unauthorized")}}</p>
            <p class="ln-sub" v-if="!chosen.online">{{ t('desk.offlineTip') }}</p>
            <p class="ln-sub" v-if="!chosen.online && chosen.lastSeenAt">{{t('devices.lastSeen')}} · {{formatRelativeTime(chosen.lastSeenAt)}}</p>
            <p class="ln-sub" v-if="chosen.approved && !chosen.trusted && chosen.approvedUntil">{{t('devices.expires')}} · {{formatApprovalExpiry(chosen.approvedUntil)}}</p>
            <DeviceAuthorizationActions :approved="chosen.approved" :trusted="chosen.trusted" :pending="!!pendingDeviceId"
              :can-review="waiting.has(chosen.id)" :initial-hours="settings.authorizationExpiryHours"
              @allow="(trusted,hours) => chosen && approve(chosen.id,trusted,hours)" @reject="reject(chosen.id)" @forget="requestForget(chosen)"/>
          </section>
          <section class="peer-section">
            <h3 class="ln-title"><Clock3 :size="16"/>{{t("desk.deviceActivity")}}</h3>
            <p v-if="!activity.length" class="ln-sub">{{t("desk.noActivity")}}</p>
            <RouterLink v-for="task in activity" :key="task.id" class="activity ln-row" :to="{name:'transfers',query:{task:task.id}}">
              <FileMark :name="task.files[0]?.name || ''" />
              <span class="ln-grow">
                <strong class="ln-trunc">{{task.files[0]?.name}}</strong>
                <small class="ln-row">{{t(task.sourceDeviceId===chosen.id?'desk.toLocal':'desk.fromLocal')}} <ArrowRight :size="12"/>{{formatBytes(task.totalBytes)}}</small>
              </span>
              <small>{{formatRelativeTime(task.createdAt)}}</small><ChevronRight :size="14"/>
            </RouterLink>
          </section>
        </div>
        <div v-else class="ln-panel ln-empty pairing">
          <div class="ln-row"><DeviceArt type="desktop"/><ArrowRight :size="20"/><DeviceArt type="phone"/></div>
          <h2>{{t("desk.noPaired")}}</h2><p class="ln-sub">{{t("desk.sameNetwork")}}</p>
          <AppButton v-if="app.serverRunning" variant="secondary" @click="connect"><QrCode :size="15"/>{{t('app.connectDevice')}}</AppButton>
        </div>
      </Transition>
    </div>
    <ConfirmDialog :visible="!!forgetTarget" :title="t('devices.forgetConfirmTitle')"
      :description="t('devices.forgetConfirmDescription',{name:forgetTarget?.name??'',seen:lastSeenLabel})"
      :confirm-label="t('devices.forget')" tone="danger" @confirm="confirmForget" @cancel="forgetTarget=null"/>
  </div>
</template>
<style scoped>
.device-space {display:grid;grid-template-columns:clamp(300px,35%,410px) minmax(0,1fr);align-items:start;gap:18px;}
.directory,.peer-card {overflow:hidden;}
.directory .ln-head {padding:17px;}
.device-list {display:grid;gap:5px;padding:10px;max-height:55vh;overflow:auto;}
.peer,.host-location,.activity {text-align:left;padding:12px;gap:12px;color:var(--color-text-primary);}
.peer {width:100%;cursor:pointer;background:none;border:1px solid transparent;border-radius:var(--radius-md);min-width:0;font-size:var(--text-base);}
.peer:hover,.activity:hover {background:var(--color-hover);}
.peer[aria-pressed=true] {background:var(--color-selected);border-color:color-mix(in srgb,var(--color-brand-primary) 30%,transparent);}
.peer strong,.host-location strong,.activity strong {font-weight:var(--weight-semibold);}
.peer small,.host-location small,.activity small,.peer-status {font-size:var(--text-xs);margin-top:5px;color:var(--color-text-secondary);}
.peer-status {margin:0;white-space:nowrap;}.peer-status.online{color:var(--ln-good);}
.host-location {background:var(--ln-tint);border-top:1px solid var(--color-border);padding:16px 21px;gap:12px;}
.host-location>svg {color:var(--color-text-brand);}
.dot {width:7px;height:7px;background:var(--color-text-tertiary);border-radius:50%;}
.dot.on {background:var(--color-state-success);}
.peer-overview {padding:22px 29px 22px 19px;display:flex;align-items:center;gap:14px;border-bottom:1px solid var(--color-border);}
.peer-overview .device-art {width:100px;height:108px;}
.peer-overview h2 {font-size:var(--text-xl);margin:0 0 6px;}
.peer-overview p {margin-bottom:8px;user-select:text;}
.peer-section {padding:21px 25px;}
.peer-section+.peer-section {border-top:1px solid var(--color-border);}
.peer-section h3 {margin-bottom:12px;}
.peer-section p+p{margin-top:5px;}
.activity {text-decoration:none;margin-inline:-10px;border-radius:var(--radius-md);padding:11px;}
.activity small {margin-top:3px;}
.pairing {padding:70px 20px;}
.pairing .device-art {width:93px;height:95px;}
.pairing>div {margin-bottom:13px;color:var(--color-text-brand);}
@container workspace (max-width:850px){
 .device-space {grid-template-columns:270px minmax(0,1fr);gap:12px;}
 .peer {gap:6px;padding:9px 7px;}.peer-overview{flex-wrap:wrap;gap:8px;padding:16px;}
 .peer-overview .device-art {width:65px;height:77px;}.peer-section{padding:16px;}
}
@container workspace (max-width:690px){
 .device-space {grid-template-columns:minmax(0,1fr);}.device-list{max-height:190px;}
}
@media(prefers-reduced-motion:no-preference){
 .peer,.activity {transition:background-color var(--transition-normal),border-color var(--transition-normal);}
 .peer .device-art {transition:transform var(--transition-spring);}
 .peer:hover .device-art {transform:rotate(-4deg) translateY(-2px);}
}
</style>
