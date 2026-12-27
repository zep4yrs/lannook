<script setup lang="ts">
import { computed, ref } from "vue";
import { Check, CircleAlert, RotateCw, ArrowUpRight, ArrowLeft, X } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { useDevicesStore } from "@/stores/devices";
import { useTransfersStore } from "@/stores/transfers";
import { useAppStore } from "@/stores/app";
import { dispatchRetryable, dispatchStats, deliverable } from "@/utils/dispatch";
import { displayStatus, isOutgoingInvitation } from "@/utils/transferState";
import { formatBytes } from "@/utils/format";
import { resendDispatchMember } from "@/services/tauri";
import type { TransferTask } from "@/types";
import AppButton from "@/components/ui/AppButton.vue";
import ConfirmDialog from "@/components/common/ConfirmDialog.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
import FileMark from "@/components/common/FileMark.vue";

const props=defineProps<{ tasks: TransferTask[]; pending: string | null }>();
defineEmits<{ back: []; withdraw: [id: string] }>();
const app = useAppStore();
const devices = useDevicesStore();
const transfers = useTransfersStore();
const {t}=useLocale();
const stats = computed(() => dispatchStats(props.tasks));
const busyId=ref("");
const retrying=ref<TransferTask | null>(null);
const device=(task: TransferTask) => devices.devices.find(d=>d.id===task.targetDeviceId);
const name=(task:TransferTask) => device(task)?.name || task.targetDeviceId;
const states=computed(()=>props.tasks.map(task=>({
  task, peer:device(task), label:name(task), percent:task.status==="completed" ? 100 : Math.min(99,Math.floor(task.progress*100)),
  done:task.status==="completed", sending:task.status==="transferring", retry:dispatchRetryable(task),
  issue:dispatchRetryable(task)||task.status==="rejected",
})));
const graphHeight=computed(()=>Math.max(1,props.tasks.length)*86);
function path(i:number) {
  const from = graphHeight.value/2;
  const to = i*86+43;
  return `M0 ${from} H24 C84 ${from} 54 ${to} 108 ${to} H144`;
}
function stateName(task: TransferTask) {
  const status=displayStatus(task);
  if(status==="awaiting_acceptance") return t("flight.running");
  if(status==="cancelled") return t("flight.cancelled");
  return t(`transfer.status.${status}`);
}

async function retry() {
  const task=retrying.value;
  retrying.value=null;
  if (!task || busyId.value || !dispatchRetryable(task) || !deliverable(device(task))) return;
  busyId.value=task.id;
  try {
    const result=await resendDispatchMember(task.id);
    if (result.dispatchId!==task.dispatchId || result.members.length!==1 || !result.members[0].success) {
      throw new Error(t("flight.limit"));
    }
    await transfers.fetchTransfers();
    app.pushToast("success", t("flight.retried",{name:name(task)}));
  } catch(error) {
    app.pushToast("error",t("home.sendFailedTitle"),String(error));
  } finally { busyId.value=""; }
}
</script>

<template>
  <section v-if="tasks.length" class="distribution">
    <header>
      <div><strong>{{ stats.done===tasks.length ? t('flight.done') : t('flight.active') }}</strong>
        <span aria-live="polite">{{ t('flight.progress',{done:stats.done,count:tasks.length}) }}</span>
      </div>
      <AppButton variant="secondary" size="sm" @click="$emit('back')"><ArrowLeft :size="15" />{{ t("flight.new") }}</AppButton>
    </header>
    <div class="flow-scene">
      <div class="flow-origin">
        <div class="flow-host">
          <DeviceArt type="desktop"/>
          <div><strong>{{ t('flight.host') }}</strong><small>{{ t('flight.filesIn',{count:tasks[0].files.length}) }}</small></div>
        </div>
        <div class="origin-stats">{{ formatBytes(stats.sent) }} <span>/ {{ formatBytes(stats.total) }}</span></div>
        <div class="flow-track"><i :style="{width:stats.progress*100+'%'}" /></div>
      </div>
      <svg class="connections" :style="{height:graphHeight+'px'}" preserveAspectRatio="none" :viewBox="`0 0 144 ${graphHeight}`" aria-hidden="true">
        <g v-for="(row,i) in states" :key="row.task.id" :class="{done:row.done,moving:row.sending,issue:row.issue}">
          <path :d="path(i)" class="branch" />
          <path v-if="row.sending || row.done" :d="path(i)" class="fill" pathLength="100" :style="{strokeDasharray:row.percent+' 101'}"/>
          <path v-if="row.sending" :d="path(i)" class="pulse" pathLength="100" />
        </g>
      </svg>
      <div class="endpoints">
        <div v-for="row in states" :key="row.task.id" class="endpoint" :class="{done:row.done,issue:row.issue}">
          <DeviceArt :platform="row.peer?.platform" :type="row.peer?.deviceType" />
          <RouterLink :to="{name:'transfers',query:{task:row.task.id}}" :aria-label="t('flight.open',{name:row.label})" class="endpoint-info">
            <strong :title="row.label"><span>{{ row.label }}</span> <ArrowUpRight :size="13" /></strong>
            <small>{{ stateName(row.task) }}
              <template v-if="row.sending"> · {{ row.percent }}% <template v-if="row.task.speedBytesPerSecond"> · {{ formatBytes(row.task.speedBytesPerSecond) }}/s</template></template>
              <template v-else-if="row.task.dispatchAttempt"> · {{ t('flight.attempt',{count:row.task.dispatchAttempt+1}) }}</template>
            </small>
            <span v-if="row.sending" class="flow-track"><i :style="{width:row.percent+'%'}"/></span>
          </RouterLink>
          <AppButton v-if="isOutgoingInvitation(row.task)" variant="ghost" size="sm" :loading="pending===row.task.id" :disabled="!!pending" @click="$emit('withdraw',row.task.id)">
            <X :size="14" />{{ t("home.withdrawRequest") }}
          </AppButton>
          <AppButton v-else-if="row.retry" variant="secondary" size="sm" :loading="busyId===row.task.id"
            :disabled="!!busyId || !app.serverRunning || !deliverable(row.peer)" @click="retrying=row.task">
            <RotateCw :size="14"/>{{ t("flight.resend") }}
          </AppButton>
          <span v-else-if="row.done" class="flow-check"><Check :size="14" :stroke-width="3" /></span>
          <CircleAlert v-else-if="row.issue" :size="18" />
        </div>
      </div>
    </div>
    <div class="flow-manifest">
      <div v-for="file in tasks[0].files" :key="file.id" :title="file.name">
        <FileMark :name="file.name" /><span>{{ file.name }}</span><small>{{ formatBytes(file.size) }}</small>
      </div>
    </div>
    <ConfirmDialog :visible="!!retrying" :title="t('flight.retry',{name: retrying ? name(retrying) : ''})"
      :description="t('flight.retryHint')" :confirm-label="t('flight.resend')" @confirm="retry" @cancel="retrying=null" />
  </section>
</template>

<style scoped>
.distribution { padding:22px 25px; }
.distribution header,header div,.flow-host,.endpoint,.flow-manifest,.flow-manifest div,.endpoint-info strong { display:flex;align-items:center;gap:12px; }
.distribution header {justify-content:space-between;flex-wrap:wrap;}
header strong {font-size:var(--text-md);}
header span,small,.origin-stats span {font-size:var(--text-xs);color:var(--color-text-secondary);}
.flow-scene {display:grid;align-items:center;min-height:270px;grid-template-columns:minmax(150px, .7fr) minmax(70px,.8fr) minmax(300px,1.4fr);padding:20px 3%;max-height:395px;overflow:auto;
  margin:14px 0 12px;background:radial-gradient(ellipse at left,var(--color-brand-primary-soft),transparent 65%),var(--color-surface-page);border-radius:var(--radius-lg);}
.flow-origin,.endpoint {padding:16px;background:var(--color-surface-card);border:1px solid var(--color-border);border-radius:var(--radius-lg);box-shadow:var(--shadow-sm);}
.flow-origin {min-width:0;padding:20px;}
.flow-host small,.endpoint-info small {display:block;margin-top:3px;}
.flow-check {flex:none;display:grid;place-items:center;border-radius:var(--radius-lg);width:46px;height:46px;background:var(--color-brand-primary);color:white;}
.origin-stats {font-size:var(--text-lg);font-weight:var(--weight-semibold);font-variant-numeric:tabular-nums;margin-top:18px;}
.flow-track {display:block;width:100%;height:5px;overflow:hidden;background:var(--color-surface-inset);margin-top:8px;border-radius:9px;}
.flow-track i {display:block;height:100%;background:linear-gradient(90deg,var(--color-brand-primary),var(--color-accent));border-radius:inherit;transition:width .28s ease-out;}
.connections {width:100%;height:100%;min-height:0;overflow:visible;fill:none;stroke-width:2;stroke-linecap:round;}
.connections path {vector-effect:non-scaling-stroke;}
.branch {stroke:color-mix(in srgb,var(--color-text-tertiary) 38%,transparent);stroke-dasharray:4 6;}
.moving .branch,.done .branch {stroke:var(--color-brand-primary-soft);stroke-dasharray:none;}
.fill,.pulse {stroke:var(--color-brand-primary);}
.fill {transition:stroke-dasharray .26s;}
.pulse {stroke:var(--color-accent);stroke-width:4;stroke-dasharray:3 97;}
.done .fill{stroke:var(--color-state-success);}
.issue .branch {stroke:var(--color-state-error);}
.endpoints {display:grid;grid-auto-rows:86px;align-items:center;}
.endpoint {padding:10px 14px;min-width:0;}
.endpoint-info {flex:1;min-width:0;color:var(--color-text-primary);text-decoration:none;}
.endpoint-info strong {gap:4px;overflow-wrap:anywhere;font-size:var(--text-base);}
.endpoint-info strong span {overflow:hidden;white-space:nowrap;text-overflow:ellipsis;}
.endpoint-info strong svg {opacity:0;flex:none;}
.endpoint-info:hover strong svg,.endpoint-info:focus-visible strong svg {opacity:1;}
.endpoint small {font-variant-numeric:tabular-nums;}
.endpoint.done small {color:color-mix(in srgb,var(--color-state-success) 75%,var(--color-text-primary));}
.endpoint.issue small {color:var(--color-state-error);}
.flow-check {width:23px;height:23px;background:var(--color-state-success);}
.flow-manifest {flex-wrap:wrap;max-height:92px;overflow:auto;}
.flow-manifest div {padding-right:10px;gap:8px;font-size:var(--text-sm);max-width:100%;}
.flow-manifest span {text-overflow:ellipsis;white-space:nowrap;overflow:hidden;max-width:190px;}
@container desk (max-width:735px) {
  .distribution{padding:16px;}
  .flow-scene {grid-template-columns:minmax(0,1fr);padding:12px;max-height:none;}
  .flow-origin{padding:12px;}.flow-host {float:left;margin-right:14px;}
  .origin-stats{margin-top:0;}.flow-track{width:auto;}.connections{display:none;}
  .endpoints{grid-auto-rows:minmax(82px,auto);}
}
@media (prefers-reduced-motion:no-preference) {
  .pulse {animation:flow-pulse 1.7s linear infinite;}
  .flow-check {animation:flow-done .36s cubic-bezier(.2,.9,.4,1.3);}
}
@keyframes flow-pulse {to{stroke-dashoffset:-100;}}
@keyframes flow-done {from {transform:scale(.45); opacity:0;}}
</style>
