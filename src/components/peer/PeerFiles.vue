<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { Plus, X, FilePlus2, ArrowRight, CheckCircle2 } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { getFileMetadata,pickFiles,type PickedFile } from "@/services/tauri";
import { peerIssue } from "@/services/peer";
import { usePeerStore } from "@/stores/peer";
import { formatBytes } from "@/utils/format";
import FileMark from "@/components/common/FileMark.vue";

const {t}=useLocale();
const peer=usePeerStore();
const files=ref<PickedFile[]>([]);
const dragging=ref(false);
const reading=ref(false);
const bytes=computed(()=>files.value.reduce((sum,row)=>sum+row.size,0));
const success=ref(0);
let mounted=true,off:UnlistenFn|undefined;
async function add(paths?:string[]){
  if(peer.busy || reading.value)return;
  reading.value=true;
  success.value=0;
  try{
    const found=paths ? await getFileMetadata(paths) : await pickFiles();
    if(!mounted || !found.length)return;
    const list=new Map(files.value.map(row=>[row.path,row]));
    for(const file of found)list.set(file.path,file);
    if(list.size>256)throw new Error("Maximum 256 files");
    files.value=[...list.values()];
  }catch(cause){peer.problem=peerIssue(cause);}
  finally{reading.value=false;}
}
onMounted(async()=>{
  try{
    const stop=await getCurrentWindow().onDragDropEvent(({payload})=>{
      dragging.value=payload.type==="enter"||payload.type==="over";
      if(payload.type==="drop")void add(payload.paths);
    });
    if(mounted)off=stop;else stop();
  }catch{/* File picker remains available in shells without native drag events. */}
});
onUnmounted(()=>{mounted=false;off?.();});
async function send(){
  const count=files.value.length;
  if(count && await peer.perform({kind:"send",paths:files.value.map(row=>row.path)})){
    success.value=count;
    files.value=[];
  }
}
</script>

<template>
  <div class="file-desk" :class="{dragging}">
    <template v-if="!files.length">
      <button class="choose-zone ln-figure" :aria-label="t('peer.pick')" :disabled="reading||!!peer.busy" @click="add()">
        <svg viewBox="0 0 180 112" aria-hidden="true">
          <defs>
            <linearGradient id="pe-folder" x1=".2" x2=".9" y2="1"><stop stop-color="#54acff"/><stop offset="1" stop-color="#205cf7"/></linearGradient>
            <linearGradient id="pe-tile" x1=".1" x2=".8" y2=".9"><stop stop-color="#71edd9"/><stop offset="1" stop-color="#079ed7"/></linearGradient>
          </defs>
          <ellipse cx="90" cy="97" rx="61" ry="6" fill="#287af1" opacity=".09"/>
          <path d="M14 74q-10-18 8-22t14-22M137 31q32-5 28 18t-22 20" fill="none" stroke="#68b1f9" stroke-dasharray="3 5" stroke-linecap="round"/>
          <path d="M33 42q0-7 7-7h30l10 8h53q8 0 8 8l-7 34H39z" fill="#2b79f8"/>
          <g class="doc">
            <g transform="rotate(-13 72 43)"><rect x="52" y="17" width="46" height="61" rx="6" fill="#fff" stroke="#c3ddff"/><path d="M62 31h15m-15 8h25m-25 8h22" stroke="#91bbff" stroke-width="3.5" stroke-linecap="round"/></g>
            <g transform="rotate(9 112 35)"><rect x="87" y="10" width="47" height="61" rx="6" fill="white" stroke="#c3ddff"/><rect x="92" y="15" width="37" height="36" rx="4" fill="url(#pe-tile)"/><circle cx="119" cy="24" r="4" fill="white"/><path d="m92 44 13-12 8 8 5-4 11 9v6H92z" fill="#187ddd"/></g>
          </g>
          <path d="M37 61q-1-7 7-7h94q7 0 5 7l-6 28q-1 7-8 7H50q-7 0-8-7z" fill="url(#pe-folder)" stroke="#80bdff" stroke-width="1.3"/>
          <path d="M82 75h17m-6-6 6 6-6 6" fill="none" stroke="#fff" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="M27 25h8m-4-4v8M148 76h9m-4.5-4.5v9" stroke="#59a4fe" stroke-width="2" stroke-linecap="round"/>
        </svg>
        <strong>{{t(dragging?"peer.drop":"peer.sendHeader")}}</strong>
        <span class="ln-sub">{{t("peer.sendHint")}}</span>
        <span class="pe-button primary"><FilePlus2 :size="16"/>{{t("peer.pick")}}</span>
      </button>
      <p v-if="success" class="pe-good ln-sub ln-row" role="status"><CheckCircle2 :size="15"/>{{t("peer.queued",{count:success})}}</p>
    </template>
    <template v-else>
      <div class="ln-row">
        <h2 class="ln-title ln-grow">{{t("peer.selection",{count:files.length})}}</h2>
        <button class="ln-link" :disabled="!!peer.busy" @click="files=[]">{{t("peer.clear")}}</button>
        <button class="pe-button small" :disabled="reading||!!peer.busy" @click="add()"><Plus :size="14"/>{{t("peer.add")}}</button>
      </div>
      <div class="stage-list">
        <div v-for="(file,index) in files" :key="file.path" class="ln-row">
          <FileMark :name="file.name"/>
          <span class="ln-grow ln-trunc" :title="file.path">{{file.name}}</span>
          <span class="ln-sub">{{formatBytes(file.size)}}</span>
          <button class="ln-icon-btn" :disabled="!!peer.busy" :aria-label="t('peer.remove',{name:file.name})" @click="files.splice(index,1)"><X :size="16"/></button>
        </div>
      </div>
      <div class="ln-row">
        <span class="ln-sub">{{formatBytes(bytes)}}</span><div class="ln-grow"></div>
        <button class="pe-button primary" :disabled="!!peer.busy || reading" @click="send"><span class="ln-trunc">{{t("peer.send",{name:peer.snapshot.partner})}}</span><ArrowRight :size="15"/></button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.file-desk{padding:21px;display:flex;flex-direction:column;gap:16px;}
.choose-zone{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;border:1.5px dashed color-mix(in srgb,var(--color-brand-primary) 38%,var(--color-border));
  border-radius:var(--radius-lg);min-height:289px;width:100%;padding:22px;color:inherit;}
.choose-zone strong{font-size:var(--text-lg);font-weight:var(--weight-semibold);}
.choose-zone>svg:first-child{width:156px;max-width:70%;height:auto;}
.choose-zone .pe-button{margin-top:10px;}
.choose-zone:hover,.dragging .choose-zone{border-color:var(--color-brand-primary);box-shadow:0 0 0 3px var(--color-brand-primary-soft);}
.stage-list{max-height:350px;overflow:auto;min-height:160px;}
.stage-list .ln-row{border-bottom:1px solid var(--color-border);padding-block:10px;}
@media(prefers-reduced-motion:no-preference){.doc{transition:transform .35s cubic-bezier(.17,.7,.3,1.34);}.choose-zone:hover .doc,.dragging .doc{transform:translateY(-8px);}}
</style>