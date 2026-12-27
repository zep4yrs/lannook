<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch, nextTick } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, ArrowUp, FileText, Scale, ShieldCheck } from "lucide-vue-next";
import { legalConfig } from "@/config/legal";
import { useLocale } from "@/i18n";
import {
  getLegalDocument,
  isLegalDocumentType,
  type LegalDocumentType,
} from "@/content/legalDocuments";

interface Props {
  documentType: string;
}

const props = defineProps<Props>();
const router = useRouter();
const route = useRoute();
const mobile = computed(() => route.name === 'mobile-legal');
const types = ["privacy", "terms", "disclaimer"] as const;
const reader = ref<HTMLElement>();
const active = ref(0);
const progress = ref(0);
let container: HTMLElement | Window | undefined;
let frame = 0;

function back() {
  if (window.history.state?.back) router.back();
  else if (mobile.value) void router.replace({name:"mobile-help",query:route.query});
  else void router.replace("/help");
}

function scrollTo(index:number) {
  const node = index < 0 ? reader.value : reader.value?.querySelectorAll("section")[index];
  node?.scrollIntoView({
    behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth",
    block: "start"
  });
  if(index>=0) (node as HTMLElement | undefined)?.focus({preventScroll:true});
}

function measure() {
  if (frame) return;
  frame = window.requestAnimationFrame(() => {
    frame = 0;
    const el = reader.value;
    if (!el) return;
    const top = container instanceof HTMLElement ? container.getBoundingClientRect().top : 0;
    const bottom = container instanceof HTMLElement ? container.getBoundingClientRect().bottom : window.innerHeight;
    const sections = el.querySelectorAll('section');
    let index = 0;
    sections.forEach((entry, position) => { if (entry.getBoundingClientRect().top < top + 140) index = position; });
    const rect = el.getBoundingClientRect();
    const remaining = Math.max(0,rect.bottom-bottom);
    active.value = remaining < 5 ? sections.length - 1 : index;
    progress.value = Math.min(1,Math.max(0,1 - remaining/Math.max(1,rect.height-(bottom-top))));
  });
}
onMounted(() => {
  container = reader.value?.closest<HTMLElement>(".shell-content") || window;
  container.addEventListener("scroll",measure,{passive:true});
  window.addEventListener("resize",measure);
  measure();
});
watch(() => props.documentType, async () => {
  await nextTick();
  if (container instanceof HTMLElement) container.scrollTop = 0;
  else window.scrollTo(0,0);
  measure();
});
onUnmounted(() => {
  container?.removeEventListener("scroll",measure);
  window.removeEventListener("resize",measure);
  if(frame) window.cancelAnimationFrame(frame);
});
const { t, locale } = useLocale();

const resolvedDocumentType = computed<LegalDocumentType>(() =>
  isLegalDocumentType(props.documentType) ? props.documentType : "privacy"
);

const document = computed(() =>
  getLegalDocument(resolvedDocumentType.value, legalConfig)
);

const documentIcon = computed(() => {
  if (resolvedDocumentType.value === "privacy") return ShieldCheck;
  if (resolvedDocumentType.value === "terms") return FileText;
  return Scale;
});
</script>

<template>
  <div ref="reader" class="ln-page legal-page" :class="{'public-page': !mobile && route.matched.length===1}">
    <div class="reader-nav ln-row">
      <button type="button" class="ln-link" @click="back"><ArrowLeft :size="16"/>{{t('common.back')}}</button>
      <nav class="ln-row" :aria-label="t('legal.navigation')">
        <RouterLink v-for="kind in types" :key="kind" class="ln-link" replace
          :to="{name:mobile?'mobile-legal':'legal-document',params:{documentType:kind},query:mobile?route.query:{}}">
          {{t('legal.'+kind)}}
        </RouterLink>
      </nav>
    </div>
    <div class="reader-layout">
      <aside class="ln-panel">
        <div class="ln-head"><h2 class="ln-title">{{t("info.toc")}}</h2>
          <div class="track" aria-hidden="true"><i :style="{transform:`scaleX(${progress})`}"/></div>
        </div>
        <nav>
          <button v-for="(section,index) in document.sections" :key="section.title"
            :aria-current="index===active?'location':undefined" @click="scrollTo(index)">
            {{section.title}}
          </button>
        </nav>
      </aside>
      <article class="ln-panel">
        <header class="ln-figure">
          <div class="ln-side-kicker"><component :is="documentIcon" :size="17"/>{{document.eyebrow}}</div>
          <h1>{{document.title}}</h1>
          <p>{{document.summary}}</p>
        </header>
        <div class="chapter">
          <p class="notice ln-inset" role="note">{{t("legal.openSourceNotice",{license:legalConfig.license})}}</p>
          <p v-if="locale!=='zh-CN'" class="ln-sub">{{t("legal.chineseOnly")}}</p>
          <section v-for="(section,index) in document.sections" :key="section.title" tabindex="-1" :aria-labelledby="'chapter-'+index">
            <h2 :id="'chapter-'+index" :class="{important:section.important}">{{section.title}}</h2>
            <p v-for="paragraph in section.paragraphs" :key="paragraph">{{paragraph}}</p>
          </section>
          <button class="ln-link" @click="scrollTo(-1)"><ArrowUp :size="15"/>{{t("info.start")}}</button>
        </div>
      </article>
    </div>
  </div>
</template>
<style scoped>
.public-page {padding:22px clamp(15px,5vw,64px) 40px;}
.legal-page {scroll-margin-top:85px;}
.reader-nav {justify-content:space-between;margin-bottom:17px;flex-wrap:wrap;}
.reader-nav nav {flex-wrap:wrap;gap:5px;}
.reader-nav .ln-link {min-height:35px;color:var(--color-text-secondary);padding-inline:10px;}
.reader-nav a[aria-current] {color:var(--color-text-brand);background:var(--color-selected);}
.reader-layout {display:grid;grid-template-columns:clamp(224px,25%,300px) minmax(0,1fr);align-items:start;gap:18px;}
aside {position:sticky;top:18px;}
.track {height:3px;margin-top:12px;border-radius:3px;background:var(--color-border);}
.track i {display:block;height:100%;background:var(--color-brand-primary);border-radius:inherit;transform-origin:left center;}
aside nav {display:grid;gap:2px;padding:10px;}
aside button {padding:12px;font-size:var(--text-sm);cursor:pointer;background:none;border:0;border-radius:var(--radius-md);text-align:left;line-height:1.55;color:var(--color-text-secondary);}
aside button:hover {background:var(--color-hover);}
aside button[aria-current] {color:var(--color-text-brand);background:var(--color-selected);}
article {overflow:hidden;}
article header {padding:26px 31px;border-bottom:1px solid var(--color-border);}
article header h1 {font-size:clamp(23px,2.2vw,29px);margin:8px 0;letter-spacing:-.035em;}
article header p,.notice {font-size:var(--text-sm);color:var(--color-text-secondary);line-height:1.85;}
.chapter {padding:24px 31px;}
.notice {padding:14px 17px;}
section {padding:24px 0;scroll-margin-top:28px;outline:none;}
section+section {border-top:1px solid var(--color-border);}
section h2 {font-size:var(--text-lg);font-weight:var(--weight-semibold);}
section h2.important {border-left:3px solid var(--color-brand-primary);padding-left:10px;}
section p {margin-top:12px;color:var(--color-text-secondary);line-height:1.95;overflow-wrap:anywhere;font-size:max(14px,var(--text-base));}
@container workspace (max-width:750px) {
 .reader-layout {display:block;}
 aside {position:static;background:none;border:none;box-shadow:none;}
 aside .ln-head {display:none;}
 aside nav {display:flex;gap:2px;overflow:auto;margin:0 0 14px;padding:0;}
 aside button {flex:none;background:var(--color-surface-card);padding:10px;}
 article header,.chapter {padding:18px;}
 .reader-nav {margin-bottom:12px;gap:4px;}
 .reader-nav nav {gap:0;}.reader-nav .ln-link {padding-inline:5px;min-height:38px;}
 section {scroll-margin-top:100px;}
}
</style>
