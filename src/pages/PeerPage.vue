<script setup lang="ts">
import {computed,ref,watch} from "vue";
import {useRoute,useRouter,onBeforeRouteLeave,onBeforeRouteUpdate} from "vue-router";
import {ArrowLeftRight,ClipboardCopy,HardDrive,HelpCircle,Unplug,X,FolderOpen,AlertCircle,Inbox,ArrowRight,Check} from "lucide-vue-next";
import {useLocale} from "@/i18n";
import {usePeerStore} from "@/stores/peer";
import {isTauri} from "@/services/tauri";
import {type Tool} from "@/services/peer";
import PairDesk from "@/components/peer/PairDesk.vue";
import PeerRoute from "@/components/peer/PeerRoute.vue";
import PeerFiles from "@/components/peer/PeerFiles.vue";
import PeerDrive from "@/components/peer/PeerDrive.vue";
import PeerClipboard from "@/components/peer/PeerClipboard.vue";
import PeerActivity from "@/components/peer/PeerActivity.vue";
import "@/styles/peer.css";

const {t}=useLocale();
const peer=usePeerStore();
const route=useRoute();
const router=useRouter();
const s=computed(()=>peer.snapshot);
const tools=[{key:"direct",icon:ArrowLeftRight},{key:"drive",icon:HardDrive},{key:"clipboard",icon:ClipboardCopy}] as const;
const selected=computed<Tool>(()=>tools.find(v=>v.key===route.query.tool)?.key??"direct");
const ready=computed(()=>s.value.phase==="ready");
const confirm=ref(false);
const drive=ref<InstanceType<typeof PeerDrive>>();
const keepDraft=computed(()=>drive.value?.dirty??false);
const showDrive=computed(()=>selected.value==="drive" && (ready.value || keepDraft.value));
const native=isTauri();
const activeTasks=computed(()=>s.value.receipts.some(r=>["sending","receiving","offered"].includes(r.status)));
const guard=()=>drive.value?.guard()??true;
onBeforeRouteLeave(guard);
onBeforeRouteUpdate((to,from)=>to.query.tool===from.query.tool || guard());
watch(ready,()=>confirm.value=false);

function choose(tool:Tool){
  void router.replace({name:"peer",query:{tool}});
}
function stop(){
  if(!guard())return;
  if(!confirm.value && (s.value.local.folder || s.value.mounted || s.value.local.clipboard || activeTasks.value)){
    confirm.value=true;
    return;
  }
  void peer.perform({kind:"disconnect"});
}
function reviewFiles(){
  const job=peer.pending[0];
  if(job)void router.replace({name:"peer",query:{tool:job.via,job:job.id}});
}
</script>

<template>
  <div class="ln-page pe-page">
    <header class="ln-top">
      <div>
        <h1>{{t("peer.title")}}</h1>
        <p>{{t(ready?"peer.accessNote":"peer.lead")}}</p>
      </div>
      <div class="ln-head-actions">
        <RouterLink :to="{name:'help',query:{topic:'peer'}}" class="ln-link"><HelpCircle :size="16"/>{{t("peer.how")}}</RouterLink>
        <button v-if="ready" class="pe-button" :disabled="confirm" @click="stop"><Unplug :size="15"/>{{t("peer.stop")}}</button>
      </div>
    </header>
    <div v-if="!native" class="ln-panel pe-empty"><HardDrive :size="32"/>{{t("peer.onlyDesktop")}}</div>
    <template v-else>
      <div v-if="peer.problem" class="ln-alert pe-gap" role="alert"><AlertCircle :size="16"/><span class="ln-grow">{{peer.problem}}</span>
        <button class="ln-icon-btn" :aria-label="t('peer.cancel')" @click="peer.problem=''"><X :size="15"/></button>
      </div>
      <div v-if="!peer.available" class="ln-alert pe-gap" role="status">{{t("peer.offline")}}<button class="ln-link" @click="peer.refresh">{{t("peer.retry")}}</button></div>
      <div v-if="confirm" class="pe-prompt pe-confirm pe-gap" role="status">
        <span class="ln-grow">{{t("peer.endNote")}}</span>
        <div class="pe-actions">
          <button class="pe-button small" @click="confirm=false">{{t("peer.cancel")}}</button>
          <button class="pe-button small negative" @click="stop">{{t("peer.confirmStop")}}</button>
        </div>
      </div>
      <template v-if="!ready && !keepDraft">
        <PairDesk/>
        <div class="pe-preview" role="group" :aria-label="t('peer.choose')">
          <button v-for="item in tools" :key="item.key" :aria-pressed="selected===item.key" @click="choose(item.key)">
            <span class="pe-emblem"><component :is="item.icon" :size="21" :stroke-width="1.85"/></span>
            <span class="pe-preview-text">
              <b>{{t("peer."+item.key)}} <Check v-if="selected===item.key" :size="14"/></b>
              <span class="ln-sub">{{t("peer."+item.key+"Intro")}}</span>
            </span>
          </button>
        </div>
        <p class="ln-sub pe-explainer">{{t("peer.onlyDesktop")}}</p>
      </template>
      <template v-if="ready">
        <PeerRoute class="ln-panel" :alias="s.alias" :internet="s.internet" compact/>
        <div class="pe-selector">
          <div class="pe-tabs" role="group" :aria-label="t('peer.tools')">
            <button v-for="item in tools" :key="item.key" :aria-pressed="selected===item.key" @click="choose(item.key)">
              <component :is="item.icon" :size="17"/>{{t("peer."+item.key)}}
              <i v-if="item.key==='drive' && (s.remote.folder || s.local.folder) || item.key==='clipboard' && s.local.clipboard" class="pe-pulse"></i>
            </button>
          </div>
          <button v-if="peer.pending.length" class="ln-link" @click="reviewFiles"><Inbox :size="15"/>{{t("peer.newFiles",{count:peer.pending.length})}}<ArrowRight :size="13"/></button>
          <span v-else-if="s.receiveFolder" class="ln-sub pe-dest" :title="t('peer.saveAt')+' · '+s.receiveFolder"><FolderOpen :size="14"/><span class="ln-trunc">{{s.receiveFolder}}</span></span>
        </div>
      </template>
      <div v-if="ready || keepDraft" :class="['pe-workspace',{wide:showDrive}]">
        <PeerDrive v-if="showDrive" ref="drive" class="pe-appear"/>
        <div v-else-if="ready" class="ln-panel pe-content">
          <Transition mode="out-in" name="pe-switch">
            <PeerClipboard v-if="selected==='clipboard'"/>
            <PeerFiles v-else/>
          </Transition>
        </div>
        <PeerActivity v-if="ready"/>
      </div>
      <PeerActivity v-else-if="s.receipts.length"/>
    </template>
  </div>
</template>