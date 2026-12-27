<script setup lang="ts">
import { computed, inject, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowRight, ArrowRightLeft, BookOpen, ChevronRight, CircleHelp, CirclePlay, Download,
  Info, LifeBuoy, Monitor, Network, QrCode, Orbit, HardDrive, ClipboardCopy, RefreshCw, Search, ShieldCheck, Smartphone, X } from "lucide-vue-next";
import { useAppStore } from "@/stores/app";
import { useDevicesStore } from "@/stores/devices";
import { useLocale } from "@/i18n";
import { openConnectPanelKey } from "@/composables/useConnectPanel";
import DeviceArt from "@/components/common/DeviceArt.vue";
import AppButton from "@/components/ui/AppButton.vue";
import { topics, type HelpTopic } from "@/content/help";

const router = useRouter();
const route = useRoute();
const app = useAppStore();
const devices = useDevicesStore();
const { t, locale } = useLocale();
const connect = inject(openConnectPanelKey, () => {});
const query = ref("");
const icons:Record<string,typeof Monitor> = { peer:Orbit,drive:HardDrive,clipboard:ClipboardCopy,computer:Monitor,phone:Smartphone,dispatch:Network,receive:Download,
  resume:RefreshCw,relay:ArrowRightLeft,trouble:LifeBuoy,privacy:ShieldCheck };
const online = computed(() => devices.devices.filter(d => d.online && d.approved).length);
const text = (item: readonly [string,string]) => item[locale.value === "en-US" ? 1 : 0];
const matches = computed(() => {
  const words = query.value.toLowerCase().trim().split(/\s+/);
  return topics.filter(topic => {
    const haystack = [topic.title,topic.summary,topic.tip,...topic.steps].flat().join(" ").toLowerCase();
    return words.every(word => haystack.includes(word));
  });
});
const current = computed(() => matches.value.find(topic => topic.key === (route.query.topic || route.hash.slice(1))) ?? matches.value[0]);
const nextTopic = computed(() => topics.find(item => item.key === current.value?.related));
const action = computed(() => {
  switch(current.value?.action) {
    case "peer": return { label:t("nav.peer"), link:"/peer" };
    case "drive": return { label:t("peer.drive"), link:"/peer?tool=drive" };
    case "clipboard": return { label:t("peer.clipboard"), link:"/peer?tool=clipboard" };
    case "devices": return { label:t("nav.devices"), link:"/devices" };
    case "home": return { label:t("manual.openHome"), link:"/" };
    case "received": return { label:t("nav.received"), link:"/received" };
    case "authorization": return { label:t("manual.openSettings"), link:"/settings?section=security" };
    case "transfers": return { label:t("nav.transfers"), link:"/transfers" };
    default: return { label:t(app.serverRunning ? "app.connectDevice" : "app.startService"), link:"" };
  }
});
function choose(topic:HelpTopic, reset = false) {
  if (reset) query.value = "";
  void router.replace({name:"help",query:{topic:topic.key}});
}
async function follow() {
  if (action.value.link) { await router.push(action.value.link); return; }
  if (!app.serverRunning) await app.startServer();
  if (app.serverRunning) connect();
}
</script>
<template>
  <div class="ln-page manual">
    <header class="ln-top">
      <div><h1>{{t("help.title")}}</h1><p>{{t("help.subtitle")}}</p></div>
      <AppButton variant="secondary" @click="router.push({name:'home',query:{guide:'1'}})">
        <CirclePlay :size="16"/>{{t('manual.restart')}}
      </AppButton>
    </header>
    <div class="manual-spread">
      <aside class="ln-panel">
        <div class="lookup">
          <label class="ln-search">
            <Search :size="16"/>
            <input type="text" :aria-label="t('manual.search')" :placeholder="t('manual.search')" v-model="query" @keydown.esc="query=''"/>
            <button v-if="query" class="ln-icon-btn" :aria-label="t('manual.clear')" @click="query=''"><X :size="15"/></button>
          </label>
        </div>
        <nav :aria-label="t('manual.catalog')">
          <button v-for="topic in matches" :key="topic.key" type="button" class="topic ln-row"
            :aria-current="topic.key===current?.key?'page':undefined" @click="choose(topic)">
            <component :is="icons[topic.key] || CircleHelp" :size="17"/>
            <span class="ln-grow">{{text(topic.title)}}</span>
            <ChevronRight :size="14" v-if="topic.key===current?.key"/>
          </button>
        </nav>
        <div class="footnote ln-row">
          <i :class="{active:app.serverRunning}"/>
          <div class="ln-grow">
            <b>{{t("manual.health")}} · {{t(app.serverRunning ? "app.running":"app.stopped")}}</b>
            <p class="ln-sub" v-if="app.serverRunning">{{t("manual.deviceCount",{count:online})}}</p>
          </div>
        </div>
      </aside>
      <article v-if="current" class="ln-panel answer" :key="current.key">
        <div class="ln-figure answer-cover ln-row">
          <div class="ln-grow">
            <h2>{{text(current.title)}}</h2>
            <p>{{text(current.summary)}}</p>
          </div>
          <div class="diagram">
            <DeviceArt :type="current.ends[0]" />
            <span><i/></span>
            <DeviceArt :type="current.ends[1]"/>
            <template v-if="current.key==='relay'"><span><i/></span><DeviceArt type="tablet"/></template>
          </div>
        </div>
        <div class="answer-content">
          <ol>
            <li v-for="(step,index) in current.steps" :key="index"><b>{{index+1}}</b><div>{{text(step)}}</div></li>
          </ol>
          <div class="hint ln-inset">
            <Info :size="17" :aria-label="t('manual.tip')"/><span>{{text(current.tip)}}</span>
          </div>
          <div class="ln-row answer-actions">
            <AppButton @click="follow"><QrCode v-if="current.action==='connect'" :size="16"/>{{action.label}}<ArrowRight v-if="current.action!=='connect'" :size="15"/></AppButton>
            <button class="ln-link" v-if="nextTopic" @click="choose(nextTopic,true)">
              {{text(nextTopic.title)}} <ChevronRight :size="14"/>
            </button>
          </div>
        </div>
        <nav class="links ln-row" :aria-label="t('manual.links')">
          <RouterLink class="ln-link" to="/about"><BookOpen :size="15"/>{{t("prefs.openAbout")}}</RouterLink>
          <RouterLink class="ln-link" to="/legal/privacy">{{t("settings.privacy")}}</RouterLink>
          <RouterLink class="ln-link" to="/legal/terms">{{t("settings.terms")}}</RouterLink>
          <RouterLink class="ln-link" to="/legal/disclaimer">{{t("settings.disclaimer")}}</RouterLink>
        </nav>
      </article>
      <section class="ln-empty ln-panel" v-else>
        <Search :size="30"/><h2>{{t("manual.none")}}</h2>
        <button class="ln-link" @click="query=''">{{t("manual.all")}}</button>
      </section>
    </div>
  </div>
</template>
<style scoped>
.manual-spread { display:grid;grid-template-columns:clamp(266px,27%,335px) minmax(0,1fr);gap:18px;align-items:start; }
.lookup {padding:16px;border-bottom:1px solid var(--color-border);}
aside nav {padding:10px;}
.topic {background:none;color:var(--color-text-secondary);width:100%;text-align:left;padding:13px 12px;border-radius:var(--radius-md);gap:11px;border:0;cursor:pointer;font-size:var(--text-base);line-height:1.55;}
.topic svg,.hint svg {flex:none;}
.topic:hover {background:var(--color-hover);color:var(--color-text-primary);}
.topic[aria-current] {background:var(--color-selected);color:var(--color-text-brand);font-weight:var(--weight-semibold);}
.footnote {border-top:1px solid var(--color-border);padding:17px 21px;font-size:var(--text-sm);}
.footnote i {width:8px;height:8px;border-radius:50%;background:var(--color-text-tertiary);}
.footnote i.active {background:var(--color-state-success);}
.footnote p {margin-top:3px;}
.answer {overflow:hidden;}
.answer-cover {padding:26px 30px;border-bottom:1px solid var(--color-border);gap:25px;}
.answer-cover h2 {font-size:clamp(19px,2vw,23px);margin:0;letter-spacing:-.025em;}
.answer-cover p {font-size:var(--text-base);color:var(--color-text-secondary);line-height:1.7;margin:7px 0 0;}
.diagram {display:flex;align-items:center;gap:6px;flex:none;}
.diagram .device-art {height:67px;width:67px;}
.diagram span {position:relative;width:44px;height:2px;background:repeating-linear-gradient(90deg,var(--color-border-focus) 0 3px,transparent 3px 6px);}
.diagram i {position:absolute;left:0;top:-2px;width:6px;height:6px;border-radius:50%;background:var(--color-brand-primary);}
.answer-content { padding:25px 30px; }
ol {margin:0;padding:0;display:grid;gap:20px;}
li {display:flex;gap:14px;align-items:flex-start;line-height:1.85;font-size:var(--text-base);}
li b {display:grid;place-items:center;width:25px;height:25px;flex:none;border-radius:50%;background:var(--color-brand-primary-soft);font-size:var(--text-sm);color:var(--color-text-brand);font-variant-numeric:tabular-nums;}
.hint {display:flex;gap:10px;align-items:flex-start;line-height:1.8;margin:23px 0;padding:14px 17px;color:var(--color-text-secondary);font-size:var(--text-sm);}
.hint svg {margin-top:2px;color:var(--color-text-brand);}
.answer-actions {justify-content:space-between;flex-wrap:wrap;}
.links {padding:12px 25px;border-top:1px solid var(--color-border);flex-wrap:wrap;}
.links a {color:var(--color-text-secondary);}
.links a:hover {color:var(--color-text-brand);}
.links a:first-child {margin-right:auto;}
@container workspace (max-width:945px) {
  .diagram .device-art {width:48px;height:48px;}.diagram span {width:23px;}
  .answer-cover {gap:10px;flex-wrap:wrap;}.answer-cover .ln-grow {flex-basis:240px;}
  .answer-content,.answer-cover {padding:20px;}
}
@container workspace (max-width:740px) {
  .manual-spread {grid-template-columns:minmax(0,1fr);}
  aside nav {display:flex;overflow:auto;}.topic {width:auto;white-space:nowrap;}
  .footnote {display:none;}
}
@media (prefers-reduced-motion:no-preference) {
  .diagram i {animation:flow 2.4s infinite ease-in-out;}
  .diagram span:nth-of-type(2) i {animation-delay:.75s;}
  .topic {transition:background var(--transition-fast),color var(--transition-fast);}
  .answer-content li {animation:read .29s both ease-out;}
  .answer-content li:nth-child(2) {animation-delay:45ms;}
  .answer-content li:nth-child(3) {animation-delay:90ms;}
}
@keyframes flow {0% {opacity:0;left:0;}15%,75%{opacity:1;}90%,100% {left:95%;opacity:0;}}
@keyframes read {from {opacity:0;transform:translateY(5px);} to {opacity:1;transform:none;}}
</style>
