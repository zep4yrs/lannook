<script setup lang="ts">
import { computed, useId } from "vue";
import { ShieldCheck, RadioTower, Network, Globe2, LockKeyhole, ArrowLeftRight } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { usePeerStore } from "@/stores/peer";
import DeviceArt from "@/components/common/DeviceArt.vue";

const props=defineProps<{alias:string; internet:boolean; compact?:boolean}>();
const id="orbit"+useId().replace(/\W/g,"");
const {t}=useLocale();
const peer=usePeerStore();
const ready=computed(()=>peer.phase==="ready");
const link=computed(()=>peer.snapshot);
const paired=computed(()=>!!link.value.partner);
const sender=computed(()=>link.value.alias || props.alias || t("peer.this"));
const current=computed(()=>link.value.receipts.find(row=>row.status==="sending"||row.status==="receiving"));
</script>

<template>
  <div class="route-map ln-figure" :class="{compact,paired,ready,move:current,incoming:current?.incoming}">
    <div class="route-type">
      <span><component :is="internet ? Globe2 : Network" :size="15"/>{{ t(internet?"peer.wan":"peer.lan") }}</span>
      <span v-if="ready"><ShieldCheck :size="15"/>{{ t("peer.secure") }}</span>
    </div>
    <svg v-if="!compact" class="orbit-art" viewBox="0 0 700 350" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <g fill="none" stroke="currentColor" stroke-width=".7">
        <ellipse v-for="n in 5" :key="n" cx="350" cy="185" :rx="n*56+55" :ry="n*27+45" :opacity=".44-.07*n"/>
        <ellipse cx="350" cy="185" rx="300" ry="87" transform="rotate(-22 350 185)" opacity=".25"/>
        <path d="M41 279 Q265 0 667 106 M20 146 Q375 330 680 152" stroke-dasharray="2 7" opacity=".38" />
      </g>
      <g fill="currentColor">
        <circle cx="141" cy="93" r="3"/><circle cx="609" cy="258" r="3" fill="#0fbcd1"/>
        <circle cx="507" cy="70" r="2" opacity=".65"/><circle cx="204" cy="275" r="2.5" opacity=".5"/>
        <path d="M478 274h10m-5-5v10M235 68h9m-4.5-4.5v9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>
      </g>
    </svg>
    <div class="route-chain">
      <div class="station local">
        <DeviceArt type="desktop"/>
        <strong class="ln-trunc" :title="sender">{{sender}}</strong>
        <small class="ln-sub">{{t("peer.this")}}</small>
      </div>
      <div class="route-wire">
        <svg viewBox="0 0 260 72" preserveAspectRatio="none" aria-hidden="true">
          <defs>
            <linearGradient :id="id"><stop stop-color="#246bff"/><stop offset="1" stop-color="#10bad0"/></linearGradient>
          </defs>
          <g :stroke="'url(#'+id+')'" fill="none" stroke-linecap="round">
            <path d="M5 36 C65 36 64 14 116 29 S215 43 255 36" opacity=".23"/>
            <path d="M5 36 C65 36 64 58 116 43 S215 29 255 36" opacity=".23"/>
            <path d="M4 36H256" :stroke-width="ready?2:1.5" :stroke-dasharray="paired?'none':'3 6'" :opacity="ready?.72:.46"/>
            <path class="route-wave" d="M4 36H256" stroke-width="3.5" stroke-dasharray="19 244" />
          </g>
          <circle cx="4" cy="36" r="3" fill="#246bff"/><circle cx="256" cy="36" r="3" fill="#13bcd5"/>
        </svg>
        <div class="route-shield">
          <component :is="ready ? (link.route==='relay' ? RadioTower : ShieldCheck) : paired ? LockKeyhole : ArrowLeftRight" :size="compact?20:24" :stroke-width="2"/>
        </div>
        <span v-if="ready" class="route-meta">
          {{t("peer.route."+link.route)}}<i v-if="link.latency!=null"> · {{link.latency<1?'<1':link.latency}} ms</i>
        </span>
      </div>
      <div class="station remote">
        <DeviceArt type="desktop" :offline="!paired"/>
        <strong class="ln-trunc" :title="link.partner">{{link.partner||t("peer.other")}}</strong>
        <small class="ln-sub">{{t(ready?"peer.activeLine":paired?"peer.awaiting":"peer.inactive")}}</small>
      </div>
    </div>
    <div v-if="!compact" class="route-explain ln-sub"><LockKeyhole :size="14"/>{{t(internet?"peer.internetInfo":"peer.localInfo")}}</div>
  </div>
</template>

<style scoped>
.route-map {min-width:0;display:grid;grid-template-rows:auto minmax(199px,1fr) auto;padding:22px 25px;
  background:radial-gradient(ellipse at 35% 50%,var(--color-brand-primary-soft),transparent 64%),
    radial-gradient(ellipse at 79% 49%,var(--color-accent-soft),transparent 56%),var(--ln-tint);}
.route-map .orbit-art{position:absolute;inset:0;width:100%;height:100%;color:var(--color-brand-primary);opacity:.75;}
.route-type,.route-type span,.route-explain{display:flex;align-items:center;gap:6px;}
.route-type {justify-content:space-between;font-size:var(--text-sm);font-weight:500;color:var(--color-text-brand);}
.route-type span+span{color:var(--ln-good);}
.route-explain {margin:auto;max-width:450px;line-height:1.65;}
.route-explain svg{flex:none;}
.route-chain {display:grid;grid-template-columns:29% minmax(0,1fr) 29%;align-items:center;width:100%;max-width:630px;margin:auto;padding:7px 0;}
.station {text-align:center;display:flex;flex-direction:column;align-items:center;min-width:0;gap:3px;}
.station strong{font-weight:var(--weight-semibold);font-size:15px;max-width:100%;}
.station .device-art {width:clamp(72px,9vw,106px);height:auto;display:block;filter:drop-shadow(0px 12px 11px #245fd522);margin-bottom:9px;}
.route-wire {min-width:0;height:76px;margin:-56px -5px 0;position:relative;display:grid;place-items:center;}
.route-wire>svg {position:absolute;width:100%;height:100%;inset:0;overflow:visible;}
.route-shield {position:relative;display:grid;place-items:center;width:50px;height:50px;color:var(--color-text-brand);background:var(--color-surface-card);border:1px solid var(--color-border);
  box-shadow:0 5px 18px #246bff21,0 0 0 7px var(--color-brand-primary-soft);border-radius:50%;}
.ready .route-shield {background:linear-gradient(145deg,#3687ff,#1759ef);color:#fff;border-color:#5289fe;}
.route-meta{position:absolute;top:calc(50% + 26px);color:var(--color-text-brand);font-size:var(--text-xs);font-variant-numeric:tabular-nums;white-space:nowrap;font-weight:500;}
.route-meta i {font-style:normal;color:var(--color-text-secondary);}
.compact {display:flex;align-items:center;padding:16px 24px;gap:22px;}
.compact .route-type {flex-direction:column;align-items:flex-start;flex:none;gap:8px;border-right:1px solid var(--color-border-strong);padding-right:22px;}
.compact .route-chain{grid-template-columns: minmax(110px,1fr) minmax(135px,1.6fr) minmax(110px,1fr);max-width:838px;gap:8px;}
.compact .station{display:grid;grid-template-columns:auto minmax(0,1fr);text-align:left;column-gap:11px;row-gap:1px;}
.compact .station.remote{grid-template-columns:minmax(0,1fr) auto;text-align:right;}
.compact .station .device-art{width:52px;margin:0;grid-row:1/3;}
.compact .remote .device-art {grid-column:2;}
.compact .route-wire{margin:-13px 8px 0;height:46px;}
.compact .route-shield {width:36px;height:36px;box-shadow:0 0 0 5px var(--color-brand-primary-soft);}
@media (prefers-reduced-motion:no-preference) {
  .route-wave{animation:send 3.2s cubic-bezier(.45,0,.35,1) infinite;}
  .incoming .route-wave{animation-direction:reverse;}
  .move .route-wave{animation-duration:1.25s;}
  .paired .route-shield {animation:secure .44s cubic-bezier(.18,.72,.28,1.32);}
  .station .device-art{transition:transform .32s ease,filter .25s;}
  .station:hover .device-art{transform:translateY(-4px);filter:drop-shadow(0px 16px 9px #245fd52d);}
}
@keyframes secure{0%{transform:scale(.7) rotate(-9deg)}100%{transform:none}}
@keyframes send{from{stroke-dashoffset:24}to{stroke-dashoffset:-245}}
@container workspace (max-width:876px){.compact .route-type{display:none;}.compact{padding:14px 17px;}}
@container workspace (max-width:632px){
  .route-map {padding:15px;grid-template-rows:auto minmax(154px,1fr) auto;}
  .route-chain,.compact .route-chain {grid-template-columns:minmax(0,1fr) minmax(100px,1.1fr) minmax(0,1fr);}
  .compact .station,.compact .station.remote{display:flex;text-align:center;gap:3px;}
  .compact .route-wire {margin:-47px 0 0;}
  .compact .station strong{font-size:13px;}
  .route-explain {font-size:12px;}
}
</style>