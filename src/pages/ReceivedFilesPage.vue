<script setup lang="ts">
import { computed, onMounted, ref, shallowRef, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { FolderOpen, FolderSearch, Trash2, History, LayoutGrid, List, Search, X, Archive, Files, Image, FileText, Paperclip, ChevronRight } from 'lucide-vue-next';
import { useSettingsStore } from '@/stores/settings';
import { useTransfersStore } from '@/stores/transfers';
import { useDevicesStore } from '@/stores/devices';
import { useAppStore } from '@/stores/app';
import { isTauri, openReceiveFolder, revealInFolder } from '@/services/tauri';
import { inboxFiles, type InboxItem } from '@/utils/inbox';
import { formatBytes } from '@/utils/format';
import { useLocale } from '@/i18n';
import ConfirmDialog from '@/components/common/ConfirmDialog.vue';
import FileMark from '@/components/common/FileMark.vue';
import ParcelArt from '@/components/common/ParcelArt.vue';
import AppButton from '@/components/ui/AppButton.vue';
import Skeleton from '@/components/ui/Skeleton.vue';
import { useListEnter } from '@/utils/motion';

const settings=useSettingsStore();
const transfers=useTransfersStore();
const devices=useDevicesStore();
const app=useAppStore();
const route=useRoute();
const router=useRouter();
const {t, locale}=useLocale();
const deleteTarget=shallowRef<InboxItem | null>(null);
const busyId=ref("");
const query=ref("");
const mode=ref<"grid"|"list">("list");
const activeGroup=ref("allTypes");
const listRef=ref<HTMLElement | null>(null);
const files=computed(()=>inboxFiles(transfers.transfers));
const groups = [
  {key:"allTypes",icon:Files},{key:"media",icon:Image},{key:"docs",icon:FileText},
  {key:"archives",icon:Archive},{key:"others",icon:Paperclip},
];
const groupCount=(group:string)=>group==="allTypes"?files.value.length:files.value.filter(item=>item.group===group).length;
function source(id:string){return devices.devices.find(d=>d.id===id)?.name ?? id;}
const visible=computed(()=>{
  const term=query.value.trim().toLocaleLowerCase();
  return files.value.filter(item=>
    (!route.query.task || route.query.task===item.taskId) &&
    (activeGroup.value==="allTypes" || activeGroup.value===item.group) &&
    (!term || [item.name,item.original,source(item.sourceId)].some(text=>text.toLocaleLowerCase().includes(term)))
  );
});
const total=computed(()=>formatBytes(visible.value.reduce((n,file)=>n+file.size,0)));
const date=(value:string)=>new Date(value).toLocaleString(locale.value,{month:"short",day:"numeric",hour:"2-digit",minute:"2-digit"});

function reset(){
  query.value="";
  activeGroup.value="allTypes";
  if(route.query.task) void router.replace({name:"received"});
}
function setGroup(key:string){
  activeGroup.value=key;
  if(route.query.task) void router.replace({name:"received"});
}
async function reveal(file?:InboxItem){
  if(!isTauri()){ app.pushToast("info",t("received.desktopOnly"),t("received.desktopOnlyDescription"));return; }
  if(busyId.value) return;
  busyId.value=file?.id ?? "directory";
  try {
    const result=file?.savedPath ? await revealInFolder(file.savedPath) : await openReceiveFolder();
    if(!result.success) throw new Error(result.error);
  } catch {
    app.pushToast("error",t("received.openFailed"),t("received.openFailedDescription"));
  } finally {busyId.value="";}
}
async function confirmDelete(){
  const file=deleteTarget.value;
  deleteTarget.value=null;
  if(!file) return;
  await transfers.removeTransfers([file.taskId]);
  if(route.query.task===file.taskId) reset();
}
watch(()=>files.value.length,()=>{
  if(activeGroup.value!=="allTypes" && !groupCount(activeGroup.value)) activeGroup.value="allTypes";
});
useListEnter(()=>visible.value.map(item=>item.id).join(","),()=>listRef.value?.querySelectorAll(".received-item"));
onMounted(()=>void transfers.fetchTransfers());
</script>

<template>
  <div class="ln-page received-page">
    <header class="ln-top">
      <div>
        <h1>{{ t('received.title') }}</h1>
        <p>{{ t("desk.historyNote") }}</p>
      </div>
      <AppButton @click="reveal()" :loading="busyId==='directory'"><FolderOpen :size="16"/>{{t("received.openFolder")}}</AppButton>
    </header>
    <div class="library">
      <aside class="ln-panel library-nav">
        <div class="ln-figure location">
          <ParcelArt sent />
          <h2>{{t("desk.downloadsTitle")}}</h2>
          <p>{{settings.receiveFolder || t("received.openFolder")}}</p>
          <RouterLink class="ln-link" :to="{name:'settings',query:{section:'transfer'}}">
            {{t("nav.settings")}}<ChevronRight :size="14"/>
          </RouterLink>
        </div>
        <nav :aria-label="t('received.title')">
          <button type="button" v-for="group in groups" :key="group.key"
            :aria-pressed="activeGroup===group.key && !route.query.task" @click="setGroup(group.key)">
            <component :is="group.icon" :size="16" />
            <span>{{t('desk.'+group.key)}}</span><small>{{groupCount(group.key)}}</small>
          </button>
        </nav>
      </aside>
      <section class="ln-panel file-browser">
        <header class="ln-head ln-row">
          <label class="ln-search ln-grow">
            <Search :size="15"/>
            <input v-model="query" :placeholder="t('transfers.searchPlaceholder')" :aria-label="t('transfers.searchPlaceholder')"/>
            <button v-if="query" type="button" :aria-label="t('desk.searchReset')" @click="query=''"><X :size="15"/></button>
          </label>
          <div class="view-switch">
            <button type="button" class="ln-icon-btn" :aria-label="t('desk.listMode')" :title="t('desk.listMode')" :aria-pressed="mode==='list'" @click="mode='list'"><List :size="17"/></button>
            <button type="button" class="ln-icon-btn" :aria-label="t('desk.gridMode')" :title="t('desk.gridMode')" :aria-pressed="mode==='grid'" @click="mode='grid'"><LayoutGrid :size="16"/></button>
          </div>
        </header>
        <div class="library-summary ln-row">
          <strong>{{t('desk.'+activeGroup)}}</strong>
          <p class="ln-sub ln-grow">{{t('desk.receivedCount',{count:visible.length,size:total})}}</p>
          <button v-if="route.query.task" class="ln-link" @click="reset">{{t('desk.all')}}<X :size="14"/></button>
        </div>
        <div v-if="transfers.isLoading" class="loading"><Skeleton v-for="n in 3" :key="n" width="100%" height="48px"/></div>
        <div v-else-if="!visible.length" class="ln-empty">
          <FolderSearch :size="34" />
          <h2>{{t(files.length?'desk.searchNone':'received.empty')}}</h2>
          <p class="ln-sub">{{t('received.emptyHint')}}</p>
          <AppButton v-if="files.length" variant="secondary" @click="reset">{{t('desk.allTypes')}}</AppButton>
          <RouterLink v-else class="ln-link" :to="{name:'devices'}">{{t("desk.connectNew")}}<ChevronRight :size="15"/></RouterLink>
        </div>
        <div v-else ref="listRef" class="collection" :class="mode">
          <article v-for="file in visible" :key="file.id" class="received-item">
            <button class="item-main" :disabled="!!busyId" @click="reveal(file)" :title="file.savedPath ?? t('received.openFolder')">
              <FileMark :name="file.name"/>
              <span class="ln-grow">
                <strong class="ln-trunc" :title="file.name">{{file.name || t('received.unnamed')}}</strong>
                <small class="ln-trunc">{{t('received.from',{name:source(file.sourceId)})}}</small>
              </span>
            </button>
            <div class="file-meta">
              <span>{{formatBytes(file.size)}}</span>
              <small>{{date(file.date)}}</small>
            </div>
            <div class="file-actions">
              <button class="ln-icon-btn" type="button" :disabled="!!busyId" :title="t('received.reveal')" :aria-label="t('received.reveal')+' '+file.name" @click="reveal(file)"><FolderSearch :size="16"/></button>
              <RouterLink class="ln-icon-btn" :title="t('desk.openHistory')" :aria-label="t('desk.openHistory')+' '+file.name" :to="{name:'transfers',query:{task:file.taskId}}"><History :size="16"/></RouterLink>
              <button class="ln-icon-btn danger" type="button" :title="t('received.deleteRecord')" :aria-label="t('received.deleteRecord')+' '+file.name" @click="deleteTarget=file"><Trash2 :size="15"/></button>
            </div>
          </article>
        </div>
      </section>
    </div>
    <ConfirmDialog :visible="!!deleteTarget" :title="t('received.deleteConfirmTitle')"
      :description="deleteTarget && deleteTarget.siblings>1 ? t('desk.removeGrouped',{count:deleteTarget.siblings}) : t('received.deleteConfirmDescription',{name:deleteTarget?.name ?? ''})"
      :confirm-label="t('received.deleteRecord')" tone="danger" @confirm="confirmDelete" @cancel="deleteTarget=null"/>
  </div>
</template>

<style scoped>
.library {display:grid;align-items:start;grid-template-columns:clamp(224px,24%,290px) minmax(0,1fr);gap:18px;}
.library-nav {overflow:hidden;}
.location {padding:16px 20px 13px;border-bottom:1px solid var(--color-border);}
.location .parcel {width:180px;max-height:101px;margin:0 auto 6px;}
.location h2 {font-size:var(--text-base);margin:0 0 5px;font-weight:var(--weight-semibold);}
.location p {font-size:var(--text-xs);margin:0 0 5px;line-height:1.65;overflow-wrap:anywhere;color:var(--color-text-secondary);user-select:text;}
.location a {display:inline-flex;margin-left:-5px;}
.library-nav nav {display:grid;padding:10px;gap:3px;}
.library-nav button {min-width:0;display:flex;align-items:center;gap:10px;background:none;border:0;border-radius:var(--radius-md);padding:12px;color:var(--color-text-secondary);font-size:var(--text-base);cursor:pointer;}
.library-nav button:hover,.received-item:hover {background:var(--color-hover);}
.library-nav button[aria-pressed=true] {background:var(--color-selected);color:var(--color-text-brand);font-weight:var(--weight-semibold);}
.library-nav small {margin-left:auto;font-size:var(--text-xs);}
.ln-head {justify-content:space-between;}
.view-switch,.file-actions,.item-main,.received-item {display:flex;align-items:center;}
.view-switch {padding:3px;gap:2px;background:var(--color-surface-inset);border-radius:var(--radius-md);}
.view-switch button[aria-pressed=true] {background:var(--color-surface-card);box-shadow:var(--shadow-sm);color:var(--color-text-brand);}
.library-summary {padding:18px 22px 4px;gap:12px;flex-wrap:wrap;}
.collection,.loading {padding:10px 13px 15px;}
.received-item {gap:16px;padding:10px;border-radius:var(--radius-md);min-width:0;}
.list .received-item+.received-item {border-top:1px solid var(--color-border);}
.item-main {min-width:0;flex:1;gap:12px;cursor:pointer;background:none;border:0;color:inherit;text-align:left;padding:4px 0;}
.received-item .file-mark {width:40px;height:42px;}
.item-main strong {font-size:var(--text-base);font-weight:var(--weight-medium);}
.received-item small {color:var(--color-text-secondary);display:block;margin-top:4px;font-size:var(--text-xs);}
.file-meta {text-align:right;font-size:var(--text-sm);font-variant-numeric:tabular-nums;}
.grid {display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:12px;padding:18px 20px 22px;}
.grid .received-item {flex-direction:column;align-items:stretch;border:1px solid var(--color-border);padding:15px;gap:9px;}
.grid .item-main {display:grid;grid-template-columns:minmax(0,1fr);}
.grid .file-mark {width:54px;height:58px;}
.grid .file-meta {display:flex;text-align:left;flex-wrap:wrap;align-items:baseline;gap:7px;}
.grid .file-actions {justify-content:flex-end;border-top:1px solid var(--color-border);padding-top:6px;}
.ln-empty>svg {color:var(--color-text-brand);}
@container workspace (max-width:850px) {
 .list .received-item {flex-wrap:wrap;gap:7px;}.list .item-main {flex:1 1 55%;}
 .list .file-actions {margin-left:auto;}
 .file-meta {font-size:var(--text-xs);}
}
@container workspace (max-width:690px){
 .library {grid-template-columns:minmax(0,1fr);}
 .location {padding:12px 16px;}.location .parcel {float:left;width:100px;margin:0 12px 0 0;}
 .library-nav nav {display:flex;flex-wrap:wrap;}.library-nav button {padding:7px;font-size:var(--text-xs);gap:6px;}
}
@media (prefers-reduced-motion:no-preference){
 .item-main .file-mark {transition:transform var(--transition-spring);}
 .item-main:hover .file-mark {transform:translateY(-2px) rotate(-3deg);}
 .library-nav button,.received-item {transition:background var(--transition-normal);}
}
</style>
