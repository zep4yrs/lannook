<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Check, ChevronRight, QrCode, X } from "lucide-vue-next";
import { useRoute, useRouter } from "vue-router";
import { readAndMigrateLocalStorageValue } from "@/utils/storage";
import { useAppStore } from "@/stores/app";
import { useDevicesStore } from "@/stores/devices";
import { useTransfersStore } from "@/stores/transfers";
import { useLocale } from "@/i18n";
import AppButton from "@/components/ui/AppButton.vue";

const emit=defineEmits<{ connect: []; select: [] }>();
const app=useAppStore();
const devices=useDevicesStore();
const transfers=useTransfersStore();
const router=useRouter();
const route=useRoute();
const {t}=useLocale();
const KEY="lannook.first-launch-guide.v1";
function firstVisit(){
  try {return readAndMigrateLocalStorageValue(KEY,["lynqo.first-launch-guide.v1"])!=="done";}
  catch {return true;}
}
const open=ref(firstVisit());
const visible=computed(()=>open.value || route.query.guide==="1");
const paired=computed(()=>devices.onlineDevices.find(d=>d.approved));
const stage=computed(()=>!app.serverRunning ? 0 : paired.value ? 3 : devices.currentPendingApproval ? 2 : 1);
const labels=computed(()=>[t("setup.wifi"),t("setup.pair"),t("setup.ok"),t("setup.send")]);
const copy=computed(()=>{
  if(stage.value===0) return t("setup.start");
  if(stage.value===1) return t("flight.newHint");
  if(stage.value===2) return t("setup.verify");
  if(transfers.pendingFiles.length) return t("setup.queue");
  if(!devices.selectedDevice) return t("setup.choose");
  return t("setup.ready",{name:devices.selectedDevice.name});
});
function dismiss(){
  open.value=false;
  try {localStorage.setItem(KEY,"done");} catch { /* In memory until closed. */ }
  if(route.query.guide) void router.replace({name:"home"});
}
function act(){
  if(stage.value===0) void app.startServer();
  else if(stage.value===1) emit("connect");
  else if(stage.value===2) void router.push({name:"devices"});
  else if(transfers.pendingFiles.length) dismiss();
  else emit("select");
}
watch(()=>transfers.transfers.filter(task=>task.status==="completed").length,(done,before)=>{
  if(visible.value && done>before && !route.query.guide) dismiss();
});
</script>

<template>
  <Transition name="guide">
    <section v-if="visible" class="start" aria-labelledby="start-title">
      <div class="start-copy">
        <h2 id="start-title">{{t('setup.first')}}</h2>
        <ol>
          <li v-for="(label,i) in labels" :key="i" :class="{ current:i===stage, passed:i<stage }"
            :aria-current="i===stage?'step':undefined">
            <ChevronRight v-if="i" :size="13" class="next" />
            <span><Check v-if="i<stage" :size="12" :stroke-width="3"/><template v-else>{{i+1}}</template></span>
            {{label}}
          </li>
        </ol>
        <p role="status">{{copy}}</p>
      </div>
      <AppButton size="sm" variant="secondary" @click="act"><QrCode v-if="stage===1" :size="15" />
        {{stage===3 ? (transfers.pendingFiles.length ? t("setup.hide") : t("mobile.chooseFiles")) : stage===2 ? t("setup.manage") : labels[stage]}}
      </AppButton>
      <button type="button" class="close" :aria-label="t('onboarding.close')" @click="dismiss"><X :size="15"/></button>
    </section>
  </Transition>
</template>

<style scoped>
.start,.start-copy,ol,li,li>span,.close {display:flex;align-items:center;}
.start {margin-bottom:16px;background:var(--color-surface-card);border:1px solid var(--color-border);
  border-left:3px solid var(--color-brand-primary);border-radius:var(--radius-lg);padding:16px 17px 16px 20px;gap:14px;}
.start-copy {flex-wrap:wrap;gap:9px 20px;flex:1;}
h2 {font-size:var(--text-base);font-weight:var(--weight-semibold);margin:0;}
ol {gap:9px;flex-wrap:wrap;list-style:none;margin:0;padding:0;}
li {gap:6px;font-size:var(--text-xs);color:var(--color-text-secondary);}
.next {color:var(--color-text-tertiary);}
li>span {border-radius:50%;width:18px;height:18px;font-size:11px;justify-content:center;background:var(--color-surface-inset);}
.current {color:var(--color-text-brand);font-weight:var(--weight-semibold);}
.current>span {background:var(--color-brand-primary);color:white;}
.passed>span {background:var(--color-state-success-soft);color:var(--color-state-success);}
p {margin:0;flex-basis:100%;font-size:var(--text-sm);line-height:1.55;color:var(--color-text-secondary);}
.close {cursor:pointer;background:transparent;justify-content:center;color:var(--color-text-secondary);height:28px;width:28px;
  border:0;border-radius:var(--radius-md);}
.close:hover {background:var(--color-hover);}
@container desk (max-width:650px) {.start {flex-wrap:wrap;}.start-copy{flex-basis:100%;}}
@media (prefers-reduced-motion:no-preference) {
  .guide-leave-active{transition:opacity var(--transition-fast),transform var(--transition-fast);}
  .guide-leave-to{opacity:0;transform:translateY(-5px);}
  li>span {transition:background-color var(--transition-normal),color var(--transition-normal);}
}
</style>
