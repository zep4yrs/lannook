<script setup lang="ts">
import { useRouter } from "vue-router";
import { shallowRef } from "vue";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { ArrowLeft, ArrowUpRight, BookOpen, RefreshCw, ChevronRight, Download, Scale, ShieldCheck, FileText, Info } from "lucide-vue-next";
import AppButton from "@/components/ui/AppButton.vue";
import { legalConfig } from "@/config/legal";
import AppLogo from "../components/common/AppLogo.vue";
import { useAppStore } from "@/stores/app";
import { useLocale } from "@/i18n";
import { isTauri } from "@/services/tauri";
import { detectDesktopPlatform } from "@/utils/platform";
import { APP_NAME } from "@/config/brand";

const platform=detectDesktopPlatform();
const experimental=isTauri() && (platform==="mac" || platform==="linux");
const highlights=[
  {key:"pair",to:"/peer"},
  {key:"drive",to:"/peer?tool=drive"},
  {key:"clip",to:"/peer?tool=clipboard"},
  {key:"multi",to:"/help?topic=dispatch"},
] as const;
const router = useRouter();
const appStore = useAppStore();
const { t } = useLocale();
const availableUpdate = shallowRef<Update | null>(null);
const checkingUpdate = shallowRef(false);
const installing = shallowRef(false);

async function checkForUpdate() {
  if (!isTauri() || checkingUpdate.value || installing.value) return;
  checkingUpdate.value = true;
  try {
    availableUpdate.value = await check();
    appStore.pushToast(
      availableUpdate.value ? "info" : "success",
      availableUpdate.value ? t("about.updateAvailable", { version: availableUpdate.value.version }) : t("about.noUpdate"),
    );
  } catch (error) {
    appStore.pushToast("error", t("about.updateError"), error instanceof Error ? error.message : undefined);
  } finally {
    checkingUpdate.value = false;
  }
}

async function installUpdate() {
  if (!availableUpdate.value || installing.value || checkingUpdate.value) return;
  installing.value = true;
  try {
    await availableUpdate.value.downloadAndInstall();
    availableUpdate.value = null;
    appStore.pushToast("success", t("about.updateInstalled"));
  } catch (error) {
    appStore.pushToast("error", t("about.updateError"), error instanceof Error ? error.message : undefined);
  } finally {
    installing.value = false;
  }
}

function goBack() {
  if (history.state?.back) router.back();
  else void router.replace("/help");
}

const links = [
  { icon:BookOpen, label:"about.help", to:"/help" },
  { icon:ShieldCheck, label:"settings.privacy", to:"/legal/privacy" },
  { icon:FileText, label:"settings.terms", to:"/legal/terms" },
  { icon:Scale, label:"settings.disclaimer", to:"/legal/disclaimer" },
  { icon:Info, label:"prefs.about", to:"/settings?section=about" },
];

const thirdPartyLibs = [
  { name: "Vue", license: "MIT", url: "https://vuejs.org" },
  { name: "Tauri", license: "MIT / Apache-2.0", url: "https://tauri.app" },
  { name: "Lucide Icons", license: "ISC", url: "https://lucide.dev" },
  { name: "Axum", license: "MIT", url: "https://github.com/tokio-rs/axum" },
  { name: "Anime.js", license: "MIT", url: "https://animejs.com" },
  { name: "Reka UI", license: "MIT", url: "https://reka-ui.com" },
  { name: "Pinia", license: "MIT", url: "https://pinia.vuejs.org" },
  { name: "iroh", license: "MIT / Apache-2.0", url: "https://github.com/n0-computer/iroh" },
  { name: "arboard", license: "MIT / Apache-2.0", url: "https://github.com/1Password/arboard" },
  { name: "dav-server", license: "Apache-2.0", url: "https://github.com/messense/dav-server-rs" },
  { name: "cap-std", license: "Apache-2.0 / MIT", url: "https://github.com/bytecodealliance/cap-std" },
  { name: "Vue Router", license: "MIT", url: "https://router.vuejs.org" },
];
</script>

<template>
  <div class="ln-page">
    <header class="ln-top">
      <div><h1>{{t("prefs.openAbout")}}</h1></div>
      <button class="ln-link" @click="goBack"><ArrowLeft :size="15"/>{{t("about.back")}}</button>
    </header>
    <div class="ln-board">
      <article class="ln-panel identity">
        <section class="ln-figure skyline">
          <div class="ln-row wordmark"><AppLogo :size="78" /><div class="ln-grow">
            <h2>{{APP_NAME}}</h2><p>{{t("about.tagline")}}</p>
          </div></div>
          <p class="intro">{{t('info.lan')}}</p>
        </section>
        <section class="release">
          <div class="ln-row release-title">
            <div>
              <h3 class="ln-title">{{ t("info.status") }}</h3>
              <span class="version">{{appStore.appVersion==='—'?'—':'v'+appStore.appVersion}}</span>
            </div>
            <a v-if="experimental" href="https://github.com/zep4yrs/lannook/releases" class="ln-link" target="_blank" rel="noopener noreferrer">{{t("info.downloads")}}<ArrowUpRight :size="14"/></a>
            <div class="ln-row" v-else-if="isTauri()">
              <AppButton v-if="availableUpdate" :loading="installing" :disabled="checkingUpdate" @click="installUpdate">
                <Download v-if="!installing" :size="16"/>{{ installing ? t('info.updating') : t("about.installUpdate",{version:availableUpdate.version}) }}
              </AppButton>
              <AppButton v-else variant="secondary" :loading="checkingUpdate" @click="checkForUpdate">
                <RefreshCw v-if="!checkingUpdate" :size="15"/>{{checkingUpdate?t("about.checkingUpdate"):t("about.checkUpdate")}}
              </AppButton>
            </div>
          </div>
          <p class="ln-sub" v-if="isTauri()">{{t(experimental?"info.expInfo":"info.updateHint")}}</p>
          <details v-if="appStore.appVersion==='26.12.28'" class="year-end">
            <summary><span>{{t("info.last2026")}}<small v-if="experimental"> · {{t("info.experimental")}}</small></span><ChevronRight :size="16"/></summary>
            <nav :aria-label="t('info.changes')">
              <RouterLink v-for="feature in highlights" :key="feature.key" :to="feature.to" class="ln-row">
                <div class="ln-grow"><strong>{{t('info.'+feature.key+'Title')}}</strong><small>{{t('info.'+feature.key+'Note')}}</small></div>
                <ArrowUpRight :size="15"/>
              </RouterLink>
            </nav>
          </details>
        </section>
        <section class="credits">
          <h3 class="ln-title">{{t("info.notices")}}</h3>
          <div class="libraries">
            <a v-for="lib in thirdPartyLibs" :key="lib.name" :href="lib.url" target="_blank" rel="noopener noreferrer"
              :aria-label="t('info.openWeb',{name:lib.name})+' · '+lib.license" class="ln-row">
              <span>{{lib.name}}</span><small>{{lib.license}}</small><ArrowUpRight :size="13"/>
            </a>
          </div>
        </section>
      </article>
      <aside class="ln-panel">
        <div class="ln-head">
          <h2 class="ln-title"><ShieldCheck :size="19"/>{{t("info.access")}}</h2>
          <p class="ln-sub">{{t("info.privacy")}}</p>
        </div>
        <nav :aria-label="t('manual.links')">
          <RouterLink v-for="link in links" :key="link.to" class="ln-row" :to="link.to">
            <component :is="link.icon" :size="17"/><span class="ln-grow">{{t(link.label)}}</span><ChevronRight :size="15"/>
          </RouterLink>
        </nav>
        <div class="license ln-row"><span>{{t("info.project")}}</span><code>{{legalConfig.license}}</code></div>
      </aside>
    </div>
  </div>
</template>
<style scoped>
.identity {overflow:hidden;}
.year-end {margin-top:14px;border-radius:10px;background:var(--ln-tint);overflow:hidden;}
.year-end summary{padding:13px 15px;list-style:none;display:flex;align-items:center;justify-content:space-between;color:var(--color-text-brand);font-weight:var(--weight-medium);cursor:pointer;}
.year-end summary svg{transition:transform var(--transition-fast);}
.year-end[open] summary svg{transform:rotate(90deg);}
.year-end nav{padding:0 6px 7px;}
.year-end nav a{padding:11px 10px;}
.year-end nav strong{font-weight:var(--weight-semibold);}
.year-end nav small{display:block;line-height:1.65;margin-top:4px;color:var(--color-text-secondary);font-size:var(--text-sm);}
.skyline,.release,.credits {padding:25px 28px;}
.skyline,.release {border-bottom:1px solid var(--color-border);}
.wordmark {gap:16px;}
.wordmark h2 {font-size:clamp(29px,3.4vw,38px);line-height:1.15;letter-spacing:-1.5px;}
.wordmark p {margin-top:3px;color:var(--color-text-brand);font-size:var(--text-base);font-weight:var(--weight-medium);}
.intro {margin-top:16px;max-width:58ch;color:var(--color-text-secondary);line-height:1.85;font-size:var(--text-base);}
.release-title,.license {justify-content:space-between;gap:12px;flex-wrap:wrap;}
.version {display:block;margin-top:3px;font:var(--text-sm) var(--font-mono);color:var(--color-text-secondary);}
.ln-sub {margin-top:12px;line-height:1.8;}
.libraries {display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:0 24px;margin:11px -7px -9px;}
.libraries a,nav a {text-decoration:none;color:var(--color-text-primary);padding:10px 8px;border-radius:var(--radius-md);}
.libraries a:hover,nav a:hover {background:var(--color-hover);color:var(--color-text-brand);}
.libraries small {margin-left:auto;text-align:right;font-size:var(--text-xs);color:var(--color-text-secondary);}
.libraries a svg,nav a svg {color:var(--color-text-secondary);flex:none;}
nav {padding:10px;}
nav a {gap:12px;padding:13px;}
.license {border-top:1px solid var(--color-border);padding:16px 22px;font-size:var(--text-sm);color:var(--color-text-secondary);}
.license code {font-family:var(--font-mono);}
@container workspace (max-width:900px) {.skyline,.release,.credits {padding:20px;}.libraries {gap:0 8px;}.libraries a {flex-wrap:wrap;}}
@media (prefers-reduced-motion:no-preference){
  .wordmark img {transition:transform var(--transition-spring);}
  .skyline:hover img {transform:rotate(-5deg) translateY(-2px);}
  a svg {transition:transform var(--transition-fast);}
  a:hover svg:last-child {transform:translate(2px,-1px);}
}
</style>
