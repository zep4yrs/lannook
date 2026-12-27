<script setup lang="ts">
import {computed, ref, watch, nextTick} from "vue";
import {open} from "@tauri-apps/plugin-dialog";
import {ArrowLeft,ArrowUp,Check,ChevronRight,Copy,Download,Folder,FolderOpen,FolderPlus,HardDrive,Monitor,RefreshCw,Save,Search,ShieldCheck,SquarePen,X} from "lucide-vue-next";
import {useLocale} from "@/i18n";
import {usePeerStore} from "@/stores/peer";
import {useAppStore} from "@/stores/app";
import {peerQuery,peerIssue,type Entry,type DocumentContents} from "@/services/peer";
import FileMark from "@/components/common/FileMark.vue";
import {formatBytes} from "@/utils/format";

const {t,locale}=useLocale();
const peer=usePeerStore();
const app=useAppStore();
const s=computed(()=>peer.snapshot);
const local=computed(()=>s.value.local);
const remote=computed(()=>s.value.remote);
const dir=ref("");
const rows=ref<Entry[]>([]);
const filter=ref("");
const error=ref("");
const reading=ref(false);
const pending=ref("");
const grantEdit=ref(false);
const editor=ref<HTMLTextAreaElement>();
const doc=ref<(DocumentContents & {name:string; path:string; share:string; original:string; editable:boolean; crlf:boolean})>();
const saving=ref(false);
const warning=ref(false);
const saved=ref(false);
const draft=ref("");
const orphan=computed(()=>doc.value && doc.value.share!==remote.value.shareId);
const dirty=computed(()=>!!doc.value && draft.value!==doc.value.original);
const visible=computed(()=>rows.value.filter(row=>row.name.toLocaleLowerCase().includes(filter.value.toLocaleLowerCase())));
const pathOf=(file:string)=>[dir.value,file].filter(Boolean).join("/");
const crumbs=computed(()=>dir.value?dir.value.split("/"):[]);
const textLike=(r:Entry)=>!r.directory && r.size<=1_048_576 && /(?:\.(?:txt|md|log|csv|tsv|json|toml|ini|xml|yaml|yml|srt|css|html|rs|ts|js|py|java|cpp|c|h|go|sql|tex|vue|conf)|^(?:readme|license))$/i.test(r.name);
const stamp=(when:number)=>!when?"":new Intl.DateTimeFormat(locale.value,{month:"short",day:"numeric",hour:"2-digit",minute:"2-digit"}).format(when);
let ticket=0;

function guard(){
  if(!dirty.value && !saving.value)return true;
  warning.value=true;
  editor.value?.scrollIntoView({block:"nearest"});
  return false;
}
defineExpose({guard,dirty});
function closeDoc(discard=false){
  if(saving.value || (!discard && !guard()))return;
  doc.value=undefined;draft.value="";warning.value=false;error.value="";saved.value=false;
}
async function browse(path:string){
  if(!guard())return;
  const request=++ticket;
  const {generation,remote:{shareId:share}}=s.value;
  filter.value="";error.value="";
  if(!share){dir.value="";rows.value=[];reading.value=false;return;}
  reading.value=true;
  try{
    const result=await peerQuery<Entry[]>(generation,{kind:"list",share,path});
    if(request!==ticket)return;
    dir.value=path;
    rows.value=result.sort((a,b)=>Number(b.directory)-Number(a.directory)||a.name.localeCompare(b.name,locale.value,{numeric:true}));
  }catch(cause){if(request===ticket)error.value=peerIssue(cause);}
  finally{if(request===ticket)reading.value=false;}
}
watch(()=>remote.value.shareId,(share)=>{
  ++ticket;
  dir.value="";rows.value=[];reading.value=false;
  if(dirty.value || saving.value){warning.value=true;return;}
  closeDoc(true);
  if(share)void browse("");
},{immediate:true});
watch(()=>s.value.generation,()=>{pending.value="";grantEdit.value=false;});
watch(()=>local.value.shareId,()=>{grantEdit.value=false;});
watch(dirty,(modified)=>{if(modified)saved.value=false;else warning.value=false;});
async function selectFolder(){
  const gen=s.value.generation;
  try{
    const folder=await open({title:t("peer.checkPath"),directory:true,multiple:false});
    if(gen===s.value.generation && typeof folder==="string")pending.value=folder;
  }catch(cause){peer.problem=peerIssue(cause);}
}
async function publish(){
  if(!pending.value)return;
  if(await peer.perform({kind:"share",path:pending.value,editable:false}))pending.value="";
}
async function permission(editable:boolean) {
  const share=local.value.shareId;
  if(share && await peer.perform({kind:"permission",share,editable})) grantEdit.value=false;
}
async function fetchFile(row:Entry){
  const share=remote.value.shareId;
  if(share)await peer.perform({kind:"fetch",share,path:pathOf(row.name),revision:row.revision});
}
async function openText(row:Entry){
  const {generation,remote:{shareId:share,editable}}=s.value;
  if(!share || reading.value)return;
  const path=pathOf(row.name);
  const request=++ticket;
  error.value="";reading.value=true;
  try{
    const data=await peerQuery<DocumentContents>(generation,{kind:"readText",share,path,revision:row.revision});
    if(request!==ticket)return;
    const original=data.text.replace(/\r\n/g,"\n");
    doc.value={...data,name:row.name,path,share,editable,original,crlf:data.text.includes("\r\n")};
    draft.value=original;
    await nextTick();editor.value?.focus();
  }catch(cause){if(request===ticket)error.value=peerIssue(cause);}
  finally{if(request===ticket)reading.value=false;}
}
async function save(){
  const d=doc.value;
  if(!d || !d.editable || !dirty.value || orphan.value || saving.value)return;
  const text=d.crlf?draft.value.replace(/\r?\n/g,"\r\n"):draft.value;
  if(new TextEncoder().encode(text).length>1_048_576){error.value=t("peer.docHint");return;}
  saving.value=true;error.value="";
  try{
    const result=await peerQuery<{entry:Entry;digest:string}>(s.value.generation,{kind:"saveText",share:d.share,path:d.path,text,revision:d.revision,digest:d.digest});
    d.revision=result.entry.revision;d.digest=result.digest;d.original=draft.value;
    rows.value=rows.value.map(row=>row.name===d.name?result.entry:row);
    saved.value=true;warning.value=false;
  }catch(cause){error.value=peerIssue(cause);warning.value=true;}
  finally{saving.value=false;}
}
async function copyDraft(){
  try{await navigator.clipboard.writeText(draft.value);app.pushToast("success",t("peer.copied"));}
  catch{editor.value?.select();app.pushToast("info",t("peer.osDraft"));}
}
function activate(r:Entry){
  if(r.directory)void browse(pathOf(r.name));
  else if(textLike(r))void openText(r);
  else void fetchFile(r);
}
</script>

<template>
  <div class="drive-grid">
    <section class="ln-panel explorer">
      <template v-if="doc">
        <div class="ln-row ln-head">
          <button class="ln-icon-btn" :title="t('peer.backToFiles')" :aria-label="t('peer.backToFiles')" @click="closeDoc()"><ArrowLeft :size="17"/></button>
          <h2 class="ln-title ln-trunc ln-grow">{{doc.name}}</h2>
          <small v-if="dirty" class="pe-warn">{{t("peer.unsaved")}}</small>
          <button class="pe-button small" @click="copyDraft"><Copy :size="14"/>{{t("peer.copyDraft")}}</button>
          <button v-if="doc.editable && !orphan" class="pe-button primary small" :disabled="saving || !dirty" @click="save"><Save :size="15"/>{{t("peer.save")}}</button>
        </div>
        <div class="editor-body">
          <p v-if="orphan" class="ln-alert">{{t("peer.orphan")}}</p>
          <p v-else-if="saved" role="status" class="ln-sub ln-row pe-good"><Check :size="16"/>{{t("peer.saved")}}</p>
          <p v-if="error" class="ln-alert" role="alert">{{error}}</p>
          <div v-if="warning&&!saving" class="pe-actions">
            <span class="ln-sub ln-grow">{{t("peer.dirty")}}</span>
            <button v-if="!orphan" class="pe-button small" @click="warning=false;editor?.focus()">{{t("peer.stay")}}</button>
            <button class="pe-button small negative" @click="closeDoc(true);browse(dir)">{{t("peer.discard")}}</button>
          </div>
          <textarea ref="editor" v-model="draft" class="pe-input edit" spellcheck="false" :aria-label="doc.name" :readonly="!doc.editable||!!orphan||saving"
            @keydown.ctrl.s.prevent="save" @keydown.meta.s.prevent="save"></textarea>
          <div class="ln-row ln-sub"><span class="ln-trunc ln-grow">{{doc.path}}</span><span>UTF-8 · {{doc.crlf?'CRLF':'LF'}}</span></div>
        </div>
      </template>
      <template v-else>
        <div class="ln-head ln-row">
          <h2 class="ln-title ln-grow"><HardDrive :size="18"/>{{t("peer.remoteFolder")}}</h2>
          <template v-if="remote.shareId">
            <span class="ln-pill" :class="{good:remote.editable}">{{t(remote.editable?"peer.editable":"peer.readonly")}}</span>
            <button v-if="s.mappingSupported" class="pe-button small" :title="t('peer.mountTip')" :disabled="!!peer.busy"
              @click="peer.perform(s.mounted?{kind:'unmount'}:{kind:'mount',share:remote.shareId})">
              <Monitor :size="15"/>{{t(s.mounted?"peer.unmount":peer.busy==="mount"?"peer.mapping":"peer.mount")}}
            </button>
          </template>
        </div>
        <div v-if="!remote.shareId" class="pe-empty drive-empty ln-figure">
          <FolderOpen :size="43" :stroke-width="1.45"/><strong>{{t("peer.waitingShare")}}</strong>
          <p class="ln-sub">{{t("peer.askShare",{name:s.partner})}}</p>
        </div>
        <div v-else class="directory">
          <p v-if="s.mounted" class="ln-row ln-sub pe-good"><Check :size="15"/>{{t("peer.mapped",{letter:s.mounted})}}</p>
          <div class="ln-row directory-actions">
            <button class="ln-icon-btn" :title="t('peer.previous')" :aria-label="t('peer.previous')" :disabled="!dir||reading" @click="browse(crumbs.slice(0,-1).join('/'))"><ArrowUp :size="16"/></button>
            <div class="crumbs ln-grow">
              <button class="ln-link" @click="browse('')"><Folder :size="15"/>{{remote.folder}}</button>
              <template v-for="(name,i) in crumbs" :key="i"><ChevronRight :size="12"/><button class="ln-link" @click="browse(crumbs.slice(0,i+1).join('/'))">{{name}}</button></template>
            </div>
            <label class="ln-search"><Search :size="14"/><input v-model="filter" :placeholder="t('peer.filter')" :aria-label="t('peer.filter')"/></label>
            <button class="ln-icon-btn" :title="t('peer.refresh')" :aria-label="t('peer.refresh')" :disabled="reading" @click="browse(dir)"><RefreshCw :class="{'pe-spin':reading}" :size="15"/></button>
          </div>
          <p v-if="error" class="ln-alert" role="alert">{{error}} <button class="ln-link" @click="browse(dir)">{{t("peer.retry")}}</button></p>
          <div v-if="reading" class="load-lines" role="status" :aria-label="t('peer.caption')"><span v-for="i in 4" :key="i"></span></div>
          <div v-else-if="visible.length" class="file-table">
            <div class="file-row heading ln-sub"><span>{{t("peer.filename")}}</span><span>{{t("peer.changedAt")}}</span><span>{{t("peer.dimension")}}</span></div>
            <div v-for="r in visible" :key="r.name" class="file-row">
              <button class="name" :title="r.name" @click="activate(r)">
                <Folder v-if="r.directory" :size="24" class="folder-icon"/><FileMark v-else :name="r.name"/>
                <span class="ln-trunc">{{r.name}}</span>
              </button>
              <span class="stamp ln-sub">{{stamp(r.modified)}}</span>
              <span class="ln-sub">{{r.directory?t("peer.folder"):formatBytes(r.size)}}</span>
              <div class="ln-row">
                <button v-if="textLike(r)" class="ln-icon-btn" :aria-label="t(remote.editable?'peer.edit':'peer.read')+' '+r.name" :title="t(remote.editable?'peer.edit':'peer.read')" @click="openText(r)"><SquarePen :size="16"/></button>
                <button v-if="!r.directory" class="ln-icon-btn" :disabled="!!peer.busy" :title="t('peer.download')" :aria-label="t('peer.download')+' '+r.name" @click="fetchFile(r)"><Download :size="16"/></button>
                <button v-else class="ln-icon-btn" :aria-label="t('peer.open')+' '+r.name" @click="activate(r)"><ChevronRight :size="16"/></button>
              </div>
            </div>
          </div>
          <div v-else-if="!error" class="pe-empty"><FolderOpen :size="25"/><strong>{{t(filter?"peer.noMatch":"peer.folderEmpty")}}</strong><p v-if="!filter" class="ln-sub">{{t("peer.folderEmptyInfo")}}</p></div>
          <p class="ln-sub hints">{{t("peer.docHint")}} {{s.mappingSupported?t("peer.mountTip"):""}}</p>
        </div>
      </template>
    </section>

    <aside v-if="peer.phase==='ready'" class="ln-panel grant">
      <h2 class="ln-title"><FolderPlus :size="18"/>{{t("peer.localFolder")}}</h2>
      <template v-if="!local.shareId">
        <p class="ln-sub">{{t("peer.localIntro")}}</p>
        <div v-if="pending" class="pe-prompt">
          <strong>{{t("peer.confirmFolder")}}</strong>
          <code>{{pending}}</code>
          <p class="ln-sub">{{t("peer.confirmExposure")}}</p>
          <div class="pe-actions">
            <button class="pe-button small" @click="pending=''">{{t("peer.cancel")}}</button>
            <button class="pe-button primary small" :disabled="!!peer.busy" @click="publish">{{t("peer.grant")}}</button>
          </div>
        </div>
        <button v-else class="pe-button primary" :disabled="!!peer.busy" @click="selectFolder"><FolderPlus :size="16"/>{{t("peer.chooseFolder")}}</button>
      </template>
      <template v-else>
        <div class="ln-row ln-inset shared"><FolderOpen :size="22"/><b class="ln-grow ln-trunc" :title="local.folder||''">{{local.folder}}</b><span class="ln-pill">{{t(local.editable?"peer.editable":"peer.readonly")}}</span></div>
        <p class="ln-sub">{{t("peer.shared",{name:s.partner})}}</p>
        <div v-if="grantEdit" class="pe-prompt">
          <strong>{{t("peer.confirmPermission")}}</strong>
          <p class="ln-sub">{{t("peer.writeScope")}}</p>
          <div class="pe-actions">
            <button class="pe-button small" @click="grantEdit=false">{{t("peer.cancel")}}</button>
            <button class="pe-button primary small" :disabled="!!peer.busy" @click="permission(true)">{{t("peer.grantEdit")}}</button>
          </div>
        </div>
        <button v-else class="pe-button" :disabled="!!peer.busy" @click="local.editable?permission(false):grantEdit=true"><ShieldCheck :size="15"/>{{t(local.editable?"peer.revokeEdit":"peer.changeEdit")}}</button>
        <button class="pe-button negative" :disabled="!!peer.busy" @click="peer.perform({kind:'share',path:null,editable:false})"><X :size="15"/>{{t("peer.stopSharing")}}</button>
        <p v-if="local.editable" class="ln-sub">{{t("peer.writeScope")}}</p>
      </template>
      <p class="ln-sub note">{{t("peer.shareInfo")}}</p>
    </aside>
  </div>
</template>

<style scoped>
.drive-grid {display:grid;grid-template-columns:minmax(0,1fr) clamp(272px,28%,348px);gap:16px;align-items:start;}
.explorer:only-child{grid-column:1/-1;}
.explorer .ln-head {min-height:61px;flex-wrap:wrap;padding:14px 18px;}
.explorer .ln-title {min-width:122px;}
.directory,.editor-body,.grant{padding:19px;display:grid;gap:13px;grid-template-columns:minmax(0,1fr);}
.editor-body{gap:12px;}
.editor-body p{margin:0;}
.editor-body .edit{resize:vertical;min-height:310px;max-height:68vh;font:14px/1.7 Consolas,monospace;white-space:pre;overflow:auto;tab-size:4;}
.directory-actions{gap:5px;}
.directory-actions .ln-search {width:166px;min-width:95px;height:32px;}
.crumbs{display:flex;align-items:center;overflow:auto;white-space:nowrap;scrollbar-width:thin;}
.crumbs>* {flex:none;}
.file-table {max-height:410px;overflow:auto;}
.file-row{display:grid;grid-template-columns:minmax(0,1fr) 132px 85px 70px;align-items:center;min-height:52px;gap:4px;padding:2px 6px;border-bottom:1px solid var(--color-border);}
.file-row:hover{background:var(--ln-tint);}
.file-row.heading {position:sticky;top:0;z-index:1;min-height:35px;background:var(--color-surface-card);font-size:12px;}
.file-row .ln-row{justify-content:flex-end;gap:0;}
.name{display:flex;align-items:center;text-align:left;gap:9px;border:0;min-width:0;background:none;color:inherit;padding:5px 0;}
.name:hover{color:var(--color-text-brand);}
.folder-icon{color:var(--color-brand-primary);fill:var(--color-brand-primary-soft);margin-inline:4px;flex:none;}
.grant .shared{padding:13px;color:var(--color-text-brand);}
.grant p{overflow-wrap:anywhere;}
.grant .note{border-top:1px solid var(--color-border);padding-top:12px;}
.hints,.grant .note{font-size:12px;}
.drive-empty {min-height:238px;margin:18px;border-radius:var(--radius-md);}
.load-lines {display:grid;gap:18px;padding:10px 0 18px;}
.load-lines span{height:29px;border-radius:5px;background:var(--color-surface-inset);}
@container workspace (max-width:1000px){.file-row{grid-template-columns:minmax(0,1fr) 80px 69px;}.stamp,.heading span:nth-child(2){display:none;}}
@container workspace (max-width:814px){.drive-grid{grid-template-columns:minmax(0,1fr);}.directory-actions{flex-wrap:wrap;}.directory-actions .ln-search{width:132px;}}
@container workspace (max-width:530px){.editor-body,.directory,.grant{padding:13px;}.file-row{grid-template-columns:minmax(0,1fr) 63px 62px;}.file-row .ln-sub{font-size:11px;}.directory-actions .ln-search{width:100%;order:-1;}}
</style>