<script setup lang="ts">
import { computed, ref, watch, nextTick, onMounted, onBeforeUnmount } from "vue";
import { storeToRefs } from "pinia";
import { useRoute, useRouter } from "vue-router";
import { Pause, Play, Search, X, ArrowRight, ChevronDown, Send, CheckCircle2, RefreshCw, ArrowDownLeft, ArrowUpRight, Inbox } from "lucide-vue-next";
import { useMobileSessionStore } from "@/stores/mobileSession";
import { useMobileTransfers } from "@/composables/useMobileTransfers";
import { useDevicesStore } from "@/stores/devices";
import { useLocale } from "@/i18n";
import { asTimestamp } from "@/utils/browserTransfers";
import { formatSpeed, formatBytes, formatRelativeTime, formatRemaining } from "@/utils/format";
import { isActiveTask, requiresAttention } from "@/utils/transferState";
import { browserProfile } from "@/utils/deviceProfile";
import type { TransferTask } from "@/types";
import FileMark from "@/components/common/FileMark.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
import AppButton from "@/components/ui/AppButton.vue";
import Skeleton from "@/components/ui/Skeleton.vue";
import ConfirmDialog from "@/components/common/ConfirmDialog.vue";

const session = useMobileSessionStore();
const devices = useDevicesStore();
const { t, locale } = useLocale();
const { sessionToken,isApproved } = storeToRefs(session);
const {transfers,active,loading,loaded,error,busy,actionError,control,refresh,activeSend} = useMobileTransfers({sessionToken,isApproved});
const route=useRoute();
const router=useRouter();
const profile=browserProfile(navigator);
const query=ref("");
const filter=ref<"all"|"active"|"completed">("all");
const now=ref(new Date());
const cancelled=ref<TransferTask>();
const openId=ref("");
const linked=ref(false);
let timer=0;
onMounted(()=>{ timer=window.setInterval(()=>{now.value=new Date();},30000); });
onBeforeUnmount(()=>window.clearInterval(timer));
const options=computed(()=>[
  {key:"all",count:transfers.value.length},{key:"active",count:active.value.length},
  {key:"completed",count:transfers.value.filter(item=>item.status==="completed").length},
] as const);
function incoming(row:TransferTask) {
  return row.targetDeviceId===session.deviceId || row.direction==="download_from_host";
}
const isHost=(id:string)=>id==="local" || id==="desktop";
const peer=(id:string)=>devices.devices.find(item=>item.id===(isHost(id)?"desktop":id));
function name(id:string) {
  if (id===session.deviceId) return t("history.this");
  return peer(id)?.name || (isHost(id) ? t("history.host") : t("history.other"));
}
function endpoint(id:string) {
  return id===session.deviceId ? profile : peer(id) ??
    {deviceType:isHost(id)?"desktop":"browser",platform:"web"};
}
function direction(row:TransferTask) {
  return t(incoming(row) ? "history.incoming" : "history.outgoing",
    {name:name(incoming(row) ? row.sourceDeviceId : row.targetDeviceId)});
}
function status(row:TransferTask) {
  if (row.relayStage==="waiting_for_target" && isActiveTask(row)) return t("history.waitPermission");
  return t("status."+(row.status==="awaiting_acceptance"?"awaitingAcceptance":row.status));
}
const rows=computed(()=>{
  const search=query.value.trim().toLocaleLowerCase();
  return transfers.value.filter(row=>{
    if (filter.value==="active" && !isActiveTask(row)) return false;
    if (filter.value==="completed" && row.status!=="completed") return false;
    if (!search) return true;
    return [direction(row),...row.files.map(f=>f.name)].some(s=>s.toLocaleLowerCase().includes(search));
  });
});
function when(value: string) {
  const stamp=asTimestamp(value);
  return stamp ? formatRelativeTime(new Date(stamp).toISOString(),now.value) : "—";
}
function exact(value:string) {
  const stamp=asTimestamp(value);
  return stamp ? new Date(stamp).toLocaleString(locale.value,{year:"numeric",month:"2-digit",day:"2-digit",hour:"2-digit",minute:"2-digit"}) : "—";
}
function percent(row:TransferTask) {
  return Math.round(Math.max(0,Math.min(1,row.progress||0))*100);
}
function canPause(row:TransferTask) {
  return row.status==="transferring" && activeSend.value?.id===row.id && activeSend.value.view.phase==="uploading";
}
function pausableOwner(row:TransferTask) {
  return !incoming(row) && row.relayStage!=="waiting_for_target" && row.relayStage!=="downloading_to_target";
}
function canCancel(row:TransferTask) {
  return !incoming(row) && isActiveTask(row) && row.status!=="verifying" &&
    !["stopping","verifying"].includes(activeSend.value?.id===row.id ? activeSend.value.view.phase : "");
}
function choose(id:string) {
  openId.value=openId.value===id ? "" : id;
  linked.value=false;
  actionError.value="";
  void router.replace({name:"mobile-transfers",query:{token:route.query.token,task:openId.value||undefined}});
}
watch(()=>route.query.task, id=>{
  const target=typeof id==="string"?id:"";
  if (openId.value!==target) {
    query.value="";filter.value="all";openId.value=target;linked.value=!!target;
  }
},{immediate:true});
watch(()=>[openId.value,loaded.value,!!rows.value.find(row=>row.id===openId.value)] as const, async ([id,ready,found])=>{
  if (!id || !ready || !found || !linked.value) return;
  await nextTick();
  const element = [...document.querySelectorAll<HTMLElement>(".history-record")].find(el=>el.dataset.task===id);
  if (element && element.getBoundingClientRect().top > innerHeight * .48) {
    element.scrollIntoView({block:"start",behavior:matchMedia("(prefers-reduced-motion: reduce)").matches?"instant":"smooth"});
  }
  linked.value=false;
});
function reset() {query.value="";filter.value="all";}
async function confirmCancel() {
  const item=cancelled.value;
  cancelled.value=undefined;
  if (item && canCancel(item)) await control(item,"cancel");
}
</script>

<template>
  <div class="ln-page history">
    <header class="ln-top">
      <div><h1>{{t("history.title")}}</h1><p>{{t("history.here")}}</p></div>
      <button type="button" class="ln-icon-btn refresh" :disabled="loading" :aria-label="t('history.refresh')" @click="refresh">
        <RefreshCw :size="17" :class="{spinning:loading}"/>
      </button>
    </header>
    <p role="alert" class="ln-alert" v-if="error||actionError">{{actionError||error}}</p>
    <p v-if="linked && loaded && openId && !transfers.some(x=>x.id===openId)" class="ln-sub">{{t("history.unavailable")}}</p>
    <div v-if="!loaded" class="ln-panel placeholders" aria-busy="true">
      <Skeleton v-for="n in 3" :key="n" width="100%" height="68px"/>
    </div>
    <div v-else-if="!transfers.length" class="ln-panel ln-empty">
      <DeviceArt :type="profile.deviceType" :platform="profile.platform"/>
      <h2>{{ t("history.noTasks") }}</h2><p>{{ t("history.empty") }}</p>
      <RouterLink class="ln-link" :to="{name:'mobile-send',query:{token:route.query.token}}"><Send :size="15"/>{{t("history.new")}}</RouterLink>
    </div>
    <template v-else>
      <div class="history-tools">
        <div class="filters" role="group" :aria-label="t('transfers.filter')">
          <button v-for="option in options" :key="option.key" :aria-pressed="filter===option.key" @click="filter=option.key">
            {{t("transfers.filter."+option.key)}}<span>{{option.count}}</span>
          </button>
        </div>
        <label class="ln-search">
          <Search :size="16" aria-hidden="true"/>
          <input v-model="query" :placeholder="t('history.lookup')" :aria-label="t('history.lookup')"/>
          <button v-if="query" type="button" @click="query=''" :aria-label="t('desk.searchReset')"><X :size="16"/></button>
        </label>
      </div>
      <section class="ln-panel history-list">
        <div v-if="!rows.length" class="ln-empty">
          <h2>{{t(query?'history.noResults':filter==='active'?'history.noActive':'history.noFinished')}}</h2>
          <button class="ln-link" type="button" @click="reset">{{t('history.reset')}}</button>
        </div>
        <article v-for="row in rows" :key="row.id" :data-task="row.id" class="history-record">
          <button class="history-summary" type="button" :aria-expanded="openId===row.id" @click="choose(row.id)">
            <FileMark :name="row.files[0]?.name || ''"/>
            <span class="batch-heading">
              <span class="file-title"><strong class="ln-trunc">{{row.files[0]?.name||t("history.anyFiles")}}</strong><b v-if="row.files.length>1">+{{row.files.length-1}}</b></span>
              <span class="path-label"><component :is="incoming(row)?ArrowDownLeft:ArrowUpRight" :size="13"/>
                <span class="ln-trunc">{{direction(row)}}</span><span>·</span><span>{{formatBytes(row.totalBytes)}}</span>
              </span>
              <progress v-if="isActiveTask(row) && row.progress>0" max="100" :value="percent(row)" :aria-label="t('history.sent')"/>
            </span>
            <span class="batch-status" :class="{completed:row.status==='completed',attention:requiresAttention(row)}">
              <strong>{{status(row)}}</strong>
              <small>{{isActiveTask(row) && row.progress>0 ? percent(row)+"%" : when(row.completedAt || row.createdAt)}}</small>
            </span>
            <ChevronDown :size="16" class="disclosure"/>
          </button>
          <Transition name="unfold">
            <div v-if="openId===row.id" class="receipt">
              <div class="route">
                <div class="path">
                  <DeviceArt :type="endpoint(row.sourceDeviceId).deviceType" :platform="endpoint(row.sourceDeviceId).platform"/>
                  <span class="ln-trunc">{{name(row.sourceDeviceId)}}</span>
                </div>
                <div class="path-center">
                  <span v-if="row.direction==='relay'">{{t("history.relay")}}</span>
                  <span v-else-if="row.status==='transferring'">{{formatSpeed(row.speedBytesPerSecond)}}</span>
                  <span v-else>{{formatBytes(row.totalBytes)}}</span>
                  <div class="track" :class="{moving:row.status==='transferring'}"><i :style="{width:percent(row)+'%'}"/><ArrowRight :size="15"/></div>
                  <small v-if="row.status==='transferring' && row.remainingSeconds">{{formatRemaining(row.remainingSeconds)}}</small>
                </div>
                <div class="path">
                  <DeviceArt :type="endpoint(row.targetDeviceId).deviceType" :platform="endpoint(row.targetDeviceId).platform"/>
                  <span class="ln-trunc">{{name(row.targetDeviceId)}}</span>
                </div>
              </div>
              <div class="file-details">
                <header class="ln-row"><strong>{{t('history.files',{count:row.files.length})}}</strong><time>{{exact(row.createdAt)}}</time></header>
                <div v-for="file in row.files" :key="file.id" class="ln-row attachment">
                  <FileMark :name="file.name"/><span>{{file.name}}</span><small>{{formatBytes(file.size)}}</small>
                  <CheckCircle2 v-if="row.status==='completed'" :size="15"/>
                </div>
                <p v-if="row.relayStage==='waiting_for_target' && isActiveTask(row)" class="ln-sub">{{t("history.waiting")}}</p>
                <p v-else-if="row.status==='paused' && pausableOwner(row)" class="ln-sub">{{t(activeSend?.id===row.id?'history.paused':'history.originalTab')}}</p>
                <p v-else-if="row.status==='failed'" class="ln-sub">{{t("history.transferFailed")}}</p>
                <p v-else-if="row.status==='completed' && incoming(row)" class="ln-sub">{{t("history.downloads")}}</p>
                <p v-else-if="isActiveTask(row) && row.transferredBytes" class="ln-sub">{{t("history.sent")}} · {{formatBytes(row.transferredBytes)}} / {{formatBytes(row.totalBytes)}}</p>
                <div class="actions" v-if="isActiveTask(row) || activeSend?.id===row.id">
                  <AppButton v-if="session.pendingReceiveTransfer?.id===row.id" @click="session.showReceiveDialog=true"><Inbox :size="15"/>{{t("notice.receive")}}</AppButton>
                  <AppButton v-if="canPause(row)" :disabled="!!busy" @click="control(row,'pause')"><Pause :size="14"/>{{t("transfers.pause")}}</AppButton>
                  <AppButton v-if="activeSend?.id===row.id && activeSend.canResume" :disabled="!!busy" @click="control(row,'resume')"><Play :size="14"/>{{t("transfers.resume")}}</AppButton>
                  <AppButton variant="secondary" v-if="canCancel(row)" :disabled="!!busy" @click="cancelled=row"><X :size="14"/>{{t("transfers.cancel")}}</AppButton>
                  <RouterLink v-if="activeSend?.id===row.id" class="ln-link" :to="{name:'mobile-send',query:{token:route.query.token}}">{{t("history.openSend")}}</RouterLink>
                </div>
              </div>
            </div>
          </Transition>
        </article>
      </section>
    </template>
    <ConfirmDialog :visible="!!cancelled" tone="danger" :title="t('history.cancel')" :description="t('history.cancelTip')" :confirm-label="t('transfers.cancel')" :cancel-label="t('common.back')" @cancel="cancelled=undefined" @confirm="confirmCancel"/>
  </div>
</template>

<style scoped>
.history {font-size:var(--text-sm);}
.refresh {width:40px;height:40px;background:var(--color-surface-card);border:1px solid var(--color-border);}
.history-tools,.filters,.file-title,.path-label,.actions,.attachment,.route {display:flex;align-items:center;}
.history-tools {justify-content:space-between;gap:14px;margin-bottom:12px;}
.filters {gap:4px;}
.filters button {display:flex;align-items:center;gap:6px;border-radius:var(--radius-md);padding:10px 12px;color:var(--color-text-secondary);font-weight:500;white-space:nowrap;}
.filters button span {font-size:var(--text-xs);font-variant-numeric:tabular-nums;}
.filters button[aria-pressed=true] {background:var(--color-brand-primary-soft);color:var(--color-text-brand);}
.ln-search {width:min(40%,330px);min-height:40px;}
.ln-search button {display:grid;place-items:center;min-width:27px;min-height:32px;}
.placeholders {display:grid;gap:12px;padding:20px;}
.history-record {scroll-margin-block-start:78px;}
.history-record+.history-record {border-top:1px solid var(--color-border);}
.history-summary {background:none;width:100%;display:flex;align-items:center;text-align:left;gap:18px;min-height:84px;padding:15px 22px;line-height:1.55;color:var(--color-text-primary);}
.history-summary:hover {background:var(--color-hover);}
.history-summary[aria-expanded=true] {background:var(--ln-tint);}
.history-summary .file-mark {width:42px;height:42px;}
.batch-heading {flex:1;min-width:0;}
.file-title {gap:6px;font-size:var(--text-base);}
.file-title strong {font-weight:600;}
.file-title b {font-size:11px;font-weight:500;line-height:1.5;padding:1px 5px;background:var(--color-surface-inset);border-radius:5px;}
.path-label {min-width:0;gap:6px;color:var(--color-text-secondary);font-size:var(--text-xs);margin-top:4px;}
.path-label>:not(.ln-trunc) {flex:none;}
.path-label svg {color:var(--color-brand-primary);}
.batch-status {display:grid;gap:4px;text-align:right;flex:none;font-size:var(--text-xs);color:var(--color-text-brand);}
.batch-status strong {font-size:var(--text-sm);font-weight:500;}
.batch-status.completed {color:var(--ln-good);}
.batch-status.attention {color:var(--ln-wait);}
.batch-status small,.path-center small,.file-details time,.attachment small {color:var(--color-text-secondary);font-size:var(--text-xs);}
.disclosure {color:var(--color-text-secondary);flex:none;transition:transform var(--transition-fast);}
[aria-expanded=true] .disclosure {transform:rotate(180deg);}
progress {display:block;appearance:none;width:100%;height:4px;border:0;margin-top:8px;overflow:hidden;border-radius:5px;background:var(--color-border);accent-color:var(--color-brand-primary);}
progress::-webkit-progress-bar {background:var(--color-border);}
progress::-webkit-progress-value {background:var(--color-brand-primary);}
.receipt {display:grid;grid-template-columns:minmax(290px,.75fr) minmax(0,1fr);gap:28px;padding:24px;background:color-mix(in srgb,var(--ln-tint) 44%,var(--color-surface-card));}
.route {min-width:0;gap:9px;align-self:center;justify-content:center;padding:8px;}
.path {display:grid;gap:6px;justify-items:center;flex:1;min-width:0;}
.path .ln-trunc {max-width:100%;min-width:0;text-align:center;font-weight:500;}
.path .device-art {width:52px;height:52px;}
.path-center {flex:1;min-width:70px;text-align:center;position:relative;font-size:var(--text-xs);color:var(--color-text-secondary);padding-bottom:21px;}
.path-center small {position:absolute;inset:auto 0 -2px;}
.track {height:2px;margin-top:9px;position:relative;background:var(--color-border-strong);color:var(--color-brand-primary);}
.track i {display:block;height:100%;background:currentColor;}
.track svg {position:absolute;right:-4px;top:-6px;}
.file-details {min-width:0;}
.file-details header {justify-content:space-between;margin-bottom:7px;}
.file-details header strong {font-weight:600;}
.attachment {gap:9px;min-height:43px;padding:5px 0;}
.attachment span:not(.file-mark) {overflow-wrap:anywhere;flex:1;min-width:0;}
.attachment .file-mark {width:28px;height:28px;}
.attachment .file-mark :deep(svg) {width:15px;}
.attachment>svg {color:var(--ln-good);}
.attachment>svg,.attachment small {flex:none;}
.file-details p {font-size:var(--text-xs);line-height:1.6;margin-top:10px;}
.actions {flex-wrap:wrap;gap:8px;margin-top:13px;}
.actions:empty {display:none;}
@media(prefers-reduced-motion:no-preference){
 .spinning {animation:rotate .8s linear infinite;}
 .unfold-enter-active {animation:reveal .22s ease-out;}
 .unfold-leave-active {animation:reveal .12s ease-in reverse;}
 .track.moving:before {content:"";position:absolute;width:7px;height:7px;background:currentColor;top:-2px;left:0;box-shadow:0 0 0 3px var(--color-brand-primary-soft);border-radius:50%;animation:travel 1.5s ease-in-out infinite;}
 @keyframes travel {0%{opacity:.3;left:0;}70%{opacity:1;}100%{left:95%;opacity:0;}}
 @keyframes rotate {to{transform:rotate(360deg)}}
 @keyframes reveal {from{opacity:.2;transform:translateY(-6px)}}
}
@container workspace (max-width:730px) {
  .receipt {grid-template-columns:minmax(0,1fr);gap:15px;padding:14px 16px 16px;}
  .route {max-width:440px;margin:auto;width:100%;padding:0 0 6px;font-size:var(--text-xs);}
  .path .device-art {width:42px;height:42px;}
  .history-summary {padding:14px 13px;gap:10px;min-height:74px;}
  .history-summary .file-mark {width:32px;height:34px;}
  .file-title {font-size:var(--text-sm);}
  .history-tools {flex-direction:column-reverse;align-items:stretch;gap:8px;}
  .ln-search {width:100%;}
  .filters {justify-content:space-between;}
  .filters button {font-size:var(--text-sm);padding:10px 8px;}
  .batch-status strong {font-size:var(--text-xs);}
  .path-label {gap:4px;}
  .path-label>svg {display:none;}
  .ln-top {margin-bottom:16px;}
}
@container workspace (max-width:335px) {
  .history-summary {gap:7px;padding-inline:9px;}
  .disclosure {display:none;}
  .filters button {padding-inline:5px;gap:3px;font-size:var(--text-xs);}
  .ln-top>div:first-child {min-width:0;}
}
</style>
