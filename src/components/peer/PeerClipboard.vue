<script setup lang="ts">
import { computed,ref,watch } from "vue";
import { ClipboardCopy, ArrowRight, ChevronDown, FileText, ShieldCheck, Check } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { usePeerStore } from "@/stores/peer";
import { type ClipboardSelection,peerQuery,peerIssue } from "@/services/peer";
import { formatBytes } from "@/utils/format";

const {t}=useLocale();
const modifier=/Mac/i.test(navigator.platform)?"⌘":"Ctrl";
const peer=usePeerStore();
const s=computed(()=>peer.snapshot);
const active=computed(()=>s.value.local.clipboard&&s.value.remote.clipboard);
const review=ref<ClipboardSelection>();
const reading=ref(false);
watch(active,()=>review.value=undefined);
async function preview(){
  const generation=s.value.generation;
  reading.value=true;
  peer.problem="";
  try{
    const files=await peerQuery<ClipboardSelection>(generation,{kind:"inspectClipboard"});
    if(active.value && generation===s.value.generation)review.value=files;
  }catch(cause){peer.problem=peerIssue(cause);}
  finally{reading.value=false;}
}
async function send(){
  if(!review.value)return;
  await peer.perform({kind:"sendClipboard",version:review.value.version});
  review.value=undefined;
}
</script>

<template>
  <div class="pe-clip">
    <div class="ln-figure pe-keys" :class="{active}">
      <div v-for="(letter,i) in ['C','V']" :key="letter" class="key-group">
        <kbd>{{modifier}}</kbd><kbd>{{letter}}</kbd>
        <small class="ln-trunc">{{i?s.partner:s.alias}}</small>
      </div>
      <div class="key-path"><span></span><FileText :size="23"/><ArrowRight :size="15"/></div>
    </div>
    <div class="clip-body">
      <h2>{{t("peer.clipTitle")}}</h2>
      <p class="ln-sub">{{t(s.watchSupported?"peer.clipAbout":"peer.clipManual")}}</p>
      <div class="clip-setting">
        <div class="ln-grow">
          <b>{{t("peer.clipToggle")}}</b>
          <p class="ln-sub" :class="{'pe-good':active}" role="status">{{t(active?"peer.clipRunning":s.local.clipboard?"peer.clipWaiting":"peer.clipOffMsg",{name:s.partner})}}</p>
        </div>
        <button role="switch" class="pe-switcher" :aria-label="t('peer.clipToggle')" :aria-checked="s.local.clipboard" :disabled="!!peer.busy" @click="peer.perform({kind:'setClipboard',enabled:!s.local.clipboard})"><i></i></button>
      </div>
      <div class="ln-row safety"><ShieldCheck :size="17"/><span class="ln-sub">{{t("peer.clipAllowed")}}</span></div>
      <p class="ln-sub">{{t(s.watchSupported?"peer.clipTypes":"peer.manualIncoming")}}</p>
      <p v-if="s.clipboardWarning && active" class="ln-sub pe-warn" role="status">{{peerIssue(s.clipboardWarning)}}</p>
      <div v-if="active && review" class="ln-inset manual">
        <b>{{t("peer.clipReview")}}</b>
        <p class="ln-sub">{{t("peer.clipReviewHint",{name:s.partner})}}</p>
        <div class="pe-list-files">
          <div v-for="file in review.files" :key="file.name" class="ln-row ln-sub"><span class="ln-trunc ln-grow">{{file.name}}</span>{{formatBytes(file.size)}}</div>
        </div>
        <div class="pe-actions">
          <span class="ln-sub ln-grow">{{t("peer.selection",{count:review.files.length})}} · {{formatBytes(review.total)}}</span>
          <button class="pe-button small" @click="review=undefined">{{t("peer.cancel")}}</button>
          <button class="pe-button primary small" :disabled="!!peer.busy" @click="send"><Check :size="15"/>{{t("peer.confirm")}}</button>
        </div>
      </div>
      <button v-else-if="active" class="pe-button" :disabled="!!peer.busy||reading" @click="preview"><ClipboardCopy :size="16"/>{{t("peer.copyConfirm")}}</button>
      <details><summary class="ln-link">{{t("peer.clipDetails")}}<ChevronDown :size="14"/></summary>
        <p class="ln-sub">{{t("peer.clipAutocopy")}}</p>
        <p class="ln-sub">{{t("peer.clipProtected")}}</p>
      </details>
    </div>
  </div>
</template>

<style scoped>
.pe-keys {display:grid;grid-template-columns:minmax(0,1fr) 24% minmax(0,1fr);align-items:center;gap:18px;padding:27px 24px 19px;border-radius:var(--radius-lg) var(--radius-lg) 0 0;}
.key-group {display:grid;justify-content:center;grid-template-columns:auto auto;gap:10px 5px;min-width:0;}
.key-group:nth-child(2) {grid-column:3;}
.key-group small{grid-column:1/-1;max-width:132px;text-align:center;font-size:12px;color:var(--color-text-secondary);}
kbd {min-width:42px;height:39px;padding:0 10px;display:grid;place-items:center;border:1px solid var(--color-border-strong);border-radius:9px;
  background:var(--color-surface-card);box-shadow:0 4px 0 var(--color-border-strong),0 9px 15px #1a5be612;font-family:inherit;font-size:16px;font-weight:var(--weight-semibold);color:var(--color-text-primary);}
kbd+kbd {color:var(--color-text-brand);}
.key-path{grid-row:1;grid-column:2;position:relative;display:flex;align-items:center;justify-content:space-between;color:var(--color-text-brand);padding-bottom:22px;}
.key-path span{flex:1;border-top:1.5px dashed currentColor;opacity:.5;}
.key-path svg:nth-child(2){position:absolute;background:var(--ln-tint);border-radius:5px;left:42%;}
.clip-body{display:grid;justify-items:start;gap:10px;padding:20px 24px;}
.clip-body h2{margin:0;font-weight:var(--weight-semibold);font-size:var(--text-lg);}
.clip-setting{display:flex;width:100%;gap:18px;align-items:center;padding:15px 0;border-block:1px solid var(--color-border);margin:4px 0;}
.clip-setting b,.manual b{font-weight:var(--weight-semibold);}
.safety svg{flex:none;color:var(--ln-good);}
.manual {width:100%;display:grid;gap:10px;padding:14px;}
details summary{list-style:none;padding-inline:0;}
details[open] svg{transform:rotate(180deg);}
@media(prefers-reduced-motion:no-preference){
  .active .key-path svg:nth-child(2){animation:handoff 3.4s ease-in-out infinite;}
  .active kbd+kbd{animation:key-down 3.4s ease infinite;}
  .active .key-group:nth-child(2) kbd+kbd{animation-delay:1.6s;}
}
@keyframes handoff{0%,8%{opacity:0;left:0}19%,39%{opacity:1}55%,100%{opacity:0;left:84%}}
@keyframes key-down{6%{transform:translateY(3px);box-shadow:0 1px 0 var(--color-border-strong);background:var(--color-brand-primary);color:white;}12%,100%{transform:none;}}
@container workspace (max-width:540px){.pe-keys{gap:8px;padding-inline:8px;grid-template-columns:1fr 15% 1fr;}kbd{min-width:27px;height:32px;font-size:13px;padding:0 6px;}.key-group small{max-width:91px;}}
</style>