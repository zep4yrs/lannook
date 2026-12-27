<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import { Check, Copy, Globe2, Laptop, LoaderCircle, Network, ShieldCheck, X, ArrowRight } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { useAppStore } from "@/stores/app";
import { usePeerStore } from "@/stores/peer";
import { detectMode, peerIssue } from "@/services/peer";
import PeerRoute from "./PeerRoute.vue";
const {t}=useLocale();
const peer=usePeerStore();
const app=useAppStore();
const alias=ref("");
const input=ref("");
const inviteField=ref<HTMLTextAreaElement>();
const joining=ref(false);
const internet=ref(peer.snapshot.internet);
const now=ref(Date.now());
const copied=ref(false);
const s=computed(()=>peer.snapshot);
const modeMismatch=computed(()=>joining.value && detectMode(input.value)!==null && detectMode(input.value)!==internet.value);
const permitted=computed(()=>!peer.busy && peer.available && alias.value.trim() && (!joining.value || (input.value.trim() && !modeMismatch.value)));
let timer=0;
let feedback=0;

watch(()=>app.deviceName,(value,old)=>{
  if(!alias.value || alias.value===old)alias.value=(value||"LanNook").slice(0,48);
},{immediate:true});
watch(()=>s.value.expires,(expires)=>{
  window.clearInterval(timer);
  now.value=Date.now();
  if(expires)timer=window.setInterval(()=>now.value=Date.now(),1000);
},{immediate:true});
onUnmounted(()=>{window.clearInterval(timer);window.clearTimeout(feedback);});
const time=computed(()=>{
  const left=Math.max(0,Math.ceil((s.value.expires-now.value)/1000));
  return String(Math.floor(left/60)).padStart(2,"0")+":"+String(left%60).padStart(2,"0");
});

async function start(){
  if(!permitted.value)return;
  const options={alias:alias.value.trim(),internet:internet.value};
  if(await peer.perform(joining.value?{kind:"join",invite:input.value.trim(),...options}:{kind:"invite",...options})){
    input.value="";copied.value=false;
  }
}
async function copy() {
  if(s.value.phase!=="inviting")return;
  try{
    await navigator.clipboard.writeText(s.value.invite);
    copied.value=true;
    window.clearTimeout(feedback);feedback=window.setTimeout(()=>copied.value=false,2200);
  }catch{
    inviteField.value?.select();
    app.pushToast("info",t("peer.osCopy"),undefined,{key:"peer.manualCopy",duration:4000});
  }
}
</script>

<template>
  <section class="pair-layout ln-panel">
    <PeerRoute :alias="alias" :internet="peer.inSession?s.internet:internet"/>
    <div class="pair-pane">
      <Transition name="pe-switch" mode="out-in">
        <form v-if="!peer.inSession" key="prepare" @submit.prevent="start">
          <div class="pair-method" role="group" :aria-label="t('peer.inviteType')">
            <button type="button" :aria-pressed="!joining" @click="joining=false">{{t("peer.host")}}</button>
            <button type="button" :aria-pressed="joining" @click="joining=true">{{t("peer.join")}}</button>
          </div>
          <label class="pe-label">{{t("peer.device")}}
            <span class="ln-search"><Laptop :size="16"/><input v-model="alias" required maxlength="48" autocomplete="off" spellcheck="false"/></span>
          </label>
          <div class="pair-network" role="group" :aria-label="t('peer.mode')">
            <button v-for="option in [false,true]" :key="Number(option)" type="button" :aria-pressed="internet===option" @click="internet=option">
              <component :is="option?Globe2:Network" :size="16"/>{{t(option?"peer.wan":"peer.lan")}}
            </button>
          </div>
          <textarea v-if="joining" v-model="input" rows="3" :aria-label="t('peer.paste')" :placeholder="t('peer.paste')" spellcheck="false" autocomplete="off" maxlength="1400" class="pe-input ticket" @keydown.ctrl.enter.prevent="start" @keydown.meta.enter.prevent="start"></textarea>
          <p v-if="modeMismatch" class="ln-sub mismatch" role="status">{{t("peer.wrongMode")}}</p>
          <p v-else-if="!joining || internet" class="ln-sub">{{t(internet?"peer.hintWan":"peer.hintLan")}}</p>
          <button class="pe-button primary" :disabled="!permitted">{{t(joining?"peer.accept":"peer.make")}}<ArrowRight :size="16"/></button>
        </form>
        <div v-else-if="s.phase==='inviting'" key="invite" class="pair-steps">
          <h2>{{t("peer.inviteHead")}}</h2>
          <p class="ln-sub">{{t("peer.private")}}</p>
          <textarea ref="inviteField" class="pe-input ticket" :value="s.invite" readonly rows="3" :aria-label="t('peer.inviteHead')" @focus="inviteField?.select()"></textarea>
          <div class="pair-time"><span class="pe-pulse"></span>{{t("peer.expires",{time})}}</div>
          <div class="pe-actions">
            <button class="pe-button" @click="peer.perform({kind:'disconnect'})">{{t("peer.cancel")}}</button>
            <button class="pe-button primary" @click="copy"><component :is="copied?Check:Copy" :size="16"/>{{t(copied?"peer.copied":"peer.copy")}}</button>
          </div>
        </div>
        <div v-else-if="['review','confirming'].includes(s.phase)" key="review" class="pair-steps">
          <h2>{{t(s.phase==="review"?"peer.verifying":"peer.confirming")}}</h2>
          <div class="pair-code" :aria-label="s.confirmation.split('').join(' ')" role="img">
            <span v-for="(num,i) in s.confirmation" :key="i" aria-hidden="true" :style="{'--i':i}">{{num}}</span>
          </div>
          <div class="pair-time">{{t("peer.expires",{time})}}</div>
          <p class="ln-sub">{{t(s.phase==="review"?"peer.verifyDesc":"peer.confirmDesc")}}</p>
          <template v-if="s.phase==='review'">
            <button class="pe-button primary" :disabled="!!peer.busy" @click="peer.perform({kind:'decide',allow:true})"><ShieldCheck :size="17"/>{{t("peer.same")}}</button>
            <button class="ln-link" :disabled="!!peer.busy" @click="peer.perform({kind:'decide',allow:false})"><X :size="15"/>{{t("peer.different")}}</button>
          </template>
          <button v-else class="pe-button" @click="peer.perform({kind:'disconnect'})">{{t("peer.cancel")}}</button>
        </div>
        <div v-else key="wait" class="pair-steps waiting" role="status">
          <LoaderCircle :size="28" class="pe-spin"/>
          <h2>{{t("peer."+s.phase)}}</h2>
          <button class="pe-button" @click="peer.perform({kind:'disconnect'})">{{t("peer.cancel")}}</button>
        </div>
      </Transition>
      <p v-if="s.problem && !peer.problem" class="ln-sub pair-error" role="status">{{peerIssue(s.problem)}}</p>
    </div>
  </section>
</template>

<style scoped>
.pair-layout{display:grid;grid-template-columns:minmax(0,1.45fr) minmax(352px,1fr);overflow:hidden;}
.pair-pane {padding:25px clamp(24px,3vw,39px) 29px;min-height:356px;display:flex;flex-direction:column;justify-content:center;gap:11px;border-left:1px solid var(--color-border);}
.pair-pane form,.pair-steps {display:flex;flex-direction:column;gap:15px;}
.pair-method,.pair-network {display:flex;gap:4px;}
.pair-method{border-bottom:1px solid var(--color-border);margin-bottom:2px;}
.pair-method button,.pair-network button{flex:1;border:0;color:var(--color-text-secondary);background:none;font-size:var(--text-base);font-weight:500;}
.pair-method button{padding:0 9px 13px;position:relative;font-size:var(--text-md);}
.pair-method button::after{content:"";position:absolute;bottom:-1px;left:16%;width:68%;height:2px;border-radius:2px;background:var(--color-brand-primary);transform:scaleX(0);transition:transform .22s;}
.pair-method button[aria-pressed=true]::after{transform:scaleX(1);}
.pair-method button[aria-pressed=true],.pair-method button:hover,.pair-network button:hover{color:var(--color-text-brand);}
.pair-network{padding:4px;background:var(--color-surface-inset);border-radius:10px;}
.pair-network button{font-size:var(--text-sm);display:flex;align-items:center;justify-content:center;gap:6px;min-height:32px;border-radius:7px;padding-inline:6px;}
.pair-network button[aria-pressed=true]{background:var(--color-surface-card);box-shadow:var(--shadow-sm);color:var(--color-text-brand);}
.pair-steps h2 {margin:0;font-size:var(--text-lg);font-weight:var(--weight-semibold);letter-spacing:-.02em;}
.pair-steps .pe-button.primary{flex:1;}
.ticket {overflow-wrap:anywhere;resize:none;line-height:1.6;font-family:var(--font-mono,monospace);font-size:12px;}
.pair-time {display:flex;align-items:center;gap:8px;color:var(--color-text-brand);font-size:var(--text-sm);font-variant-numeric:tabular-nums;}
.waiting {align-items:center;gap:21px;}
.pair-code {display:flex;gap:6px;}
.pair-code span {display:grid;place-items:center;flex:1;min-width:0;background:var(--ln-tint);border:1px solid var(--color-border);
  color:var(--color-text-brand);font-size:clamp(23px,2.4vw,32px);padding:10px 0;font-weight:600;border-radius:var(--radius-md);font-variant-numeric:tabular-nums;}
.pair-code span:nth-child(3){margin-right:8px;}
.pair-steps .ln-link {align-self:center;}
.pair-error,.mismatch{color:var(--ln-wait);}
@media(prefers-reduced-motion:no-preference){.pair-code span{animation:digit .4s ease-out backwards;animation-delay:calc(var(--i)*45ms);}}
@keyframes digit{from{opacity:0;transform:translateY(-7px);}}
@container workspace (max-width:735px){
  .pair-layout{grid-template-columns:1fr;}
  .pair-pane{padding:20px;min-height:auto;border:0;border-top:1px solid var(--color-border);}
}
</style>