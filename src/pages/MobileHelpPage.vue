<script setup lang="ts">
import { computed, ref } from "vue";
import { RouterLink,useRoute,useRouter } from "vue-router";
import { Send, ScanLine, Download, ArrowRightLeft, LifeBuoy, ShieldCheck, ChevronDown, ArrowRight, Search, X, Lightbulb } from "lucide-vue-next";
import { browserHelp } from "@/content/browserHelp";
import { useLocale } from "@/i18n";
import { useMobileSessionStore } from "@/stores/mobileSession";
const { t,locale }=useLocale();
const session=useMobileSessionStore();
const route=useRoute();
const router=useRouter();
const query=ref("");
const icons=[ScanLine,Send,Download,LifeBuoy,ArrowRightLeft,ShieldCheck];
const text=(pair:readonly [string,string])=>pair[locale.value==="en-US"?1:0];
const list=computed(()=>browserHelp.map((topic,i)=>({...topic,icon:icons[i]})).filter(topic=>{
  const term=query.value.trim().toLocaleLowerCase();
  return !term || [topic.title,topic.summary,...topic.steps,topic.tip].some(pair=>text(pair).toLocaleLowerCase().includes(term));
}));
const selected=computed(()=>typeof route.query.topic==="string" ? route.query.topic : session.isApproved ? "" : "join");
function selectTopic(topic:string) {
  void router.replace({name:"mobile-help",query:{token:route.query.token,topic:topic===selected.value?"":topic}});
}
</script>

<template>
  <div class="ln-page mobile-book">
    <header class="ln-top">
      <div><h1>{{t("help.title")}}</h1><p>{{locale==="zh-CN"?"连接、传文件，或找回一条收发记录。":"Join, send files, or find a transfer."}}</p></div>
      <label class="ln-search"><Search :size="16"/><input v-model="query" :aria-label="t('manual.search')" :placeholder="t('manual.search')"/>
        <button v-if="query" class="ln-icon-btn" @click="query=''" :aria-label="t('manual.clear')"><X :size="15"/></button>
      </label>
    </header>
    <div class="guide-layout">
      <div class="ln-panel">
        <div v-if="!list.length" class="ln-empty">
          <h2>{{t("desk.searchNone")}}</h2><button class="ln-link" @click="query=''">{{t("desk.searchReset")}}</button>
        </div>
        <article v-for="topic in list" :key="topic.key">
          <button type="button" class="guide-summary ln-row" :aria-expanded="topic.key===selected" @click="selectTopic(topic.key)">
            <component :is="topic.icon" :size="20" :stroke-width="1.8"/>
            <span class="ln-grow"><strong>{{text(topic.title)}}</strong><small>{{text(topic.summary)}}</small></span>
            <ChevronDown class="caret" :size="16"/>
          </button>
          <Transition name="read">
            <div v-if="topic.key===selected" class="chapter">
              <ol><li v-for="step in topic.steps" :key="step[0]">{{text(step)}}</li></ol>
              <div class="tip"><Lightbulb :size="16"/><p>{{text(topic.tip)}}</p></div>
              <RouterLink class="ln-link" :to="{name:topic.action,query:{token:route.query.token}}">
                {{t(!session.isApproved?'mobile.pinEntry':topic.action==='mobile-send'?'history.new':'history.title')}}<ArrowRight :size="14"/>
              </RouterLink>
            </div>
          </Transition>
        </article>
      </div>
      <nav class="legal" :aria-label="t('settings.legal')">
        <h2 class="ln-title">{{t("settings.legal")}}</h2>
        <RouterLink v-for="key in ['terms','privacy','disclaimer']" :key="key" :to="{name:'mobile-legal',query:{token:route.query.token},params:{documentType:key}}">
          {{t('settings.'+key)}}<ArrowRight :size="14"/>
        </RouterLink>
      </nav>
    </div>
  </div>
</template>

<style scoped>
.ln-search{min-height:42px;width:min(320px,100%);}
.guide-layout {display:grid;grid-template-columns:minmax(0,1fr) 236px;align-items:start;gap:28px;}
article+article {border-top:1px solid var(--color-border);}
.guide-summary {width:100%;text-align:left;padding:18px 22px;gap:16px;color:var(--color-text-primary);line-height:1.55;}
.guide-summary svg {flex:none;color:var(--color-text-brand);}
.guide-summary .caret {color:var(--color-text-tertiary);transition:transform var(--transition-fast);}
.guide-summary[aria-expanded=true] .caret {transform:rotate(180deg);}
.guide-summary[aria-expanded=true] strong {color:var(--color-text-brand);}
.guide-summary strong {font-size:var(--text-base);font-weight:600;}
.guide-summary small {display:block;margin-top:3px;font-size:var(--text-sm);color:var(--color-text-secondary);}
.guide-summary:hover {background:var(--color-hover);}
.chapter {padding:0 26px 18px 58px;line-height:1.8;font-size:var(--text-base);}
ol {list-style:none;counter-reset:step;margin:0;padding:0;}
li {position:relative;padding-left:31px;margin-bottom:13px;}
li::before {content:counter(step);counter-increment:step;position:absolute;left:0;top:3px;line-height:21px;text-align:center;width:21px;
  font-size:12px;font-weight:600;color:var(--color-text-brand);background:var(--color-brand-primary-soft);border-radius:6px;}
.tip {display:flex;align-items:flex-start;gap:8px;background:var(--color-surface-page);border-radius:var(--radius-md);padding:11px 13px;margin:14px 0;color:var(--color-text-secondary);font-size:var(--text-sm);}
.tip svg {margin-top:4px;flex:none;color:var(--color-text-brand);}
.chapter a {width:fit-content;min-height:37px;}
.legal {display:flex;flex-direction:column;gap:6px;font-size:var(--text-sm);color:var(--color-text-secondary);padding-top:8px;}
.legal h2 {font-size:var(--text-sm);margin-bottom:8px;color:var(--color-text-secondary);}
.legal a {display:flex;align-items:center;justify-content:space-between;gap:8px;text-decoration:none;color:var(--color-text-primary);min-height:37px;}
.legal a:hover {color:var(--color-text-brand);}
@container workspace (max-width:740px){
  .guide-layout {grid-template-columns:minmax(0,1fr);gap:12px;}
  .guide-summary {padding:16px 14px;gap:12px;}
  .guide-summary small {font-size:var(--text-xs);}
  .chapter {padding:0 16px 14px;}
  .ln-search {width:100%;}
  .ln-top {margin-bottom:14px;}
  .legal {flex-direction:row;flex-wrap:wrap;gap:6px 16px;justify-content:center;}
  .legal :is(h2,svg) {display:none;}
}
@media(prefers-reduced-motion:no-preference){
  .read-enter-active {animation:page-in .18s ease-out;}
  .read-leave-active {display:none;}
  @keyframes page-in {from{transform:translateY(-5px);opacity:0;}}
}
</style>
