<script setup lang="ts">
import {computed, nextTick, ref, watch} from "vue";
import {useRoute} from "vue-router";
import {ArrowDownLeft,ArrowUpRight,ChevronDown,Check,Copy,FolderOpen,History,Inbox,X} from "lucide-vue-next";
import {useLocale} from "@/i18n";
import {formatBytes,formatClock} from "@/utils/format";
import {openReceipts,peerIssue,progress,type PeerReceipt} from "@/services/peer";
import {usePeerStore} from "@/stores/peer";
import FileMark from "@/components/common/FileMark.vue";

const peer=usePeerStore();
const {t}=useLocale();
const route=useRoute();
const expanded=ref("");
const all=ref(false);
const rows=computed(()=>openReceipts(peer.snapshot.receipts));
const ready=computed(()=>peer.phase==="ready");
const limit=computed(()=>Math.max(4,peer.pending.length));
const visible=computed(()=>all.value ? rows.value : rows.value.slice(0,limit.value));
const needsAnswer=(row:PeerReceipt)=>row.incoming && row.status==="offered";
const busy=(row:PeerReceipt)=>row.status==="sending" || row.status==="receiving";
const show=(row:PeerReceipt)=>expanded.value===row.id || needsAnswer(row);
const toggle=(row:PeerReceipt)=>expanded.value=expanded.value===row.id?"":row.id;
const recordId=(id:string)=>"peer-job-"+id;

watch(()=>[route.query.job,rows.value.length] as const,async ([job])=>{
  if(typeof job!=="string" || !rows.value.some(row=>row.id===job))return;
  expanded.value=job;
  all.value=true;
  await nextTick();
  document.getElementById(recordId(job))?.scrollIntoView({block:"nearest"});
},{immediate:true,flush:"post"});
</script>

<template>
  <section class="ln-panel pe-log">
    <header class="ln-row">
      <h2 class="ln-title ln-grow"><History :size="17"/>{{t("peer.activity")}}</h2>
      <span v-if="rows.length" class="ln-pill ln-numeric">{{rows.length}}</span>
    </header>
    <div v-if="!rows.length" class="pe-empty">
      <Inbox :size="31" :stroke-width="1.55"/>
      <strong>{{t("peer.empty")}}</strong><span class="ln-sub">{{t("peer.emptyHint")}}</span>
    </div>
    <div v-else class="pe-log-list">
      <article v-for="r in visible" :id="recordId(r.id)" :key="r.id" :class="{waiting:needsAnswer(r)}">
        <button class="summary" :aria-expanded="show(r)" :disabled="needsAnswer(r)" @click="toggle(r)">
          <FileMark :name="r.files[0].name"/>
          <div class="ln-grow">
            <div class="ln-row"><strong class="ln-trunc" :title="r.files[0].name">{{r.files[0].name}}</strong><span v-if="r.files.length>1" class="ln-pill">+{{r.files.length-1}}</span></div>
            <span class="ln-sub"><component :is="r.incoming?ArrowDownLeft:ArrowUpRight" :size="13"/>{{t("peer."+r.via)}} · {{formatBytes(r.total)}} · {{formatClock(new Date(r.createdAt).toISOString())}}</span>
          </div>
          <small :class="r.status">{{r.message==="clipboardReady"?t("peer.pasteNow"):t("peer.state."+(needsAnswer(r)?"incoming":r.status))}}<b v-if="busy(r)"> {{progress(r)}}%</b></small>
          <ChevronDown v-if="!needsAnswer(r)" :size="14" class="pe-chevron"/>
        </button>
        <progress v-if="busy(r)" :value="progress(r)" max="100"></progress>
        <div v-if="show(r)" class="pe-log-detail">
          <div v-if="r.files.length>1" class="pe-list-files">
            <div v-for="file in r.files" :key="file.name" class="ln-row ln-sub">
              <span class="ln-grow ln-trunc" :title="file.name">{{file.name}}</span>{{formatBytes(file.size)}}
            </div>
          </div>
          <p v-if="needsAnswer(r)" class="ln-sub">{{t("peer.checkBefore")}}</p>
          <p v-else-if="r.status==='failed'" class="ln-sub">{{peerIssue(r.message)}}</p>
          <div v-if="ready && (busy(r)||r.status==='offered')" class="pe-actions">
            <button class="pe-button small" :disabled="!!peer.busy" @click="peer.perform({kind:needsAnswer(r)?'decline':'cancel',id:r.id})"><X :size="14"/>{{t(needsAnswer(r)?"peer.decline":"peer.cancel")}}</button>
            <button v-if="needsAnswer(r)" class="pe-button small primary" :disabled="!!peer.busy" @click="peer.perform({kind:'accept',id:r.id})"><Check :size="14"/>{{r.files.length>1?t("peer.acceptBatch",{count:r.files.length}):t("peer.receive")}}</button>
          </div>
        </div>
        <div v-if="r.incoming && r.status==='completed' && (show(r) || r.via==='clipboard')" class="pe-actions">
          <button class="ln-link" :disabled="!!peer.busy" @click="peer.perform({kind:'reveal',id:r.id})"><FolderOpen :size="15"/>{{t("peer.reveal")}}</button>
          <button class="ln-link" :disabled="!!peer.busy" @click="peer.perform({kind:'copyFiles',id:r.id})"><Copy :size="14"/>{{t("peer.copyFiles")}}</button>
        </div>
      </article>
      <button v-if="rows.length>limit" class="ln-link pe-all" @click="all=!all">{{all?t("peer.less"):t("peer.all",{count:rows.length})}}</button>
    </div>
    <p class="ln-sub foot">{{t("peer.once")}}</p>
  </section>
</template>

<style scoped>
.pe-log>header {padding:18px 20px 16px;border-bottom:1px solid var(--color-border);}
.pe-log .pe-empty {min-height:205px;}
.pe-log-list{padding:0 17px;}
.pe-log-list article {padding:12px 0;scroll-margin:20px;}
.pe-log-list article+article{border-top:1px solid var(--color-border);}
.summary {background:none;border:0;padding:0;width:100%;display:flex;gap:9px;align-items:center;text-align:left;color:inherit;}
.summary:disabled{opacity:1;cursor:auto;}
.summary:hover:not(:disabled) strong,.summary[aria-expanded=true] strong {color:var(--color-text-brand);}
.summary strong{font-weight:var(--weight-medium);font-size:var(--text-base);}
.summary .ln-sub{display:flex;align-items:center;gap:2px;margin-top:3px;font-size:12px;flex-wrap:wrap;}
.summary small {font-size:var(--text-xs);color:var(--color-text-secondary);max-width:32%;text-align:right;}
.summary .completed{color:var(--ln-good);}
.summary .failed{color:var(--color-state-error);}
.summary .receiving,.summary .sending,.summary .offered{color:var(--color-text-brand);}
.pe-chevron {color:var(--color-text-secondary);transition:transform .2s;}
[aria-expanded=true] .pe-chevron{transform:rotate(180deg);}
.pe-log-detail{display:grid;gap:8px;padding-top:7px;}
.pe-log .pe-actions{margin-top:5px;justify-content:flex-end;gap:5px;}
progress{width:100%;height:5px;display:block;margin-top:9px;accent-color:var(--color-brand-primary);}
.foot{margin:0 17px;border-top:1px solid var(--color-border);padding:13px 1px;font-size:var(--text-xs);}
.pe-all {margin:5px auto 12px;}
</style>