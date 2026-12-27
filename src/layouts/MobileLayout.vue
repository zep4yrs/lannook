<script setup lang="ts">
import { computed, ref, onMounted, onBeforeUnmount, watch } from "vue";
import { storeToRefs } from "pinia";
import { RouterLink, RouterView, useRoute, useRouter } from "vue-router";
import { Inbox, Sun, Moon, Menu, Send, ArrowLeftRight, HelpCircle, Scale, X, ShieldCheck, ChevronRight, RefreshCw, Languages, ArrowRight } from "lucide-vue-next";
import { useAppStore } from "@/stores/app";
import { useSettingsStore } from "../stores/settings";
import { useMobileSessionStore } from "@/stores/mobileSession";
import { provideBrowserSend } from "@/composables/useBrowserSend";
import { useBrowserPeers } from "@/composables/useBrowserPeers";
import { browserProfile } from "@/utils/deviceProfile";
import DeviceArt from "@/components/common/DeviceArt.vue";
import AppDialog from "@/components/ui/AppDialog.vue";
import AppButton from "@/components/ui/AppButton.vue";
import AppLogo from "../components/common/AppLogo.vue";
import ReceiveRequestDialog from "@/components/overlays/ReceiveRequestDialog.vue";
import { fetchHostStatus } from "../services/api";
import { useLocale } from "@/i18n";
import { APP_NAME } from "@/config/brand";

provideBrowserSend();
const settingsStore = useSettingsStore();
const mobileSession = useMobileSessionStore();
const route = useRoute();
const self = browserProfile(navigator);
const {failed, refresh} = useBrowserPeers();
const reading = computed(() => route.name === "mobile-help" || route.name === "mobile-legal");
const locked = computed(() => !mobileSession.isApproved && !reading.value);
const sendingPin = ref(false);
const { t, locale, setLocale } = useLocale();
const {
  connectionError,
  connectionPhase,
  isReady,
  receiveError,
  pendingReceiveTransfer,
  showReceiveDialog,
} = storeToRefs(mobileSession);

const showMenu = ref(false);
const app = useAppStore();
const router = useRouter();
const receiveTitle = computed(() => {
  const request = pendingReceiveTransfer.value;
  if (!request) return "";
  if (mobileSession.isReceiving) return t("notice.receiving",{count:request.files.length});
  if (mobileSession.receiveDownloads.some(file=>file.status==="failed")) return t("notice.failed");
  return t("notice.incoming",{name:request.sourceDeviceName,count:request.files.length});
});
function reviewIncoming() {
  if (!pendingReceiveTransfer.value) return;
  app.dismissNotice("incoming");
  showMenu.value = false;
  showReceiveDialog.value = true;
}
function minimizeIncoming() {
  showReceiveDialog.value = false;
  if (mobileSession.isReceiving) app.pushToast("info",receiveTitle.value,undefined,{
    key:"incoming",action:{label:t("notice.progress"),run:reviewIncoming},
  });
}
watch(() => pendingReceiveTransfer.value?.id, id => {
  if (!id) { app.dismissNotice("incoming"); return; }
  app.dismissNotice("mobile-connection");
  app.pushToast("info", receiveTitle.value,undefined,{
    key:"incoming",duration:8000,action:{label:t("notice.receive"),run:reviewIncoming},
  });
},{immediate:true});
watch(() => mobileSession.receivedReceipt, receipt => {
  if (!receipt) return;
  app.pushToast("success", t("notice.mobileReceived"),undefined,{
    key:"receive:"+receipt.id,
    action:{label:t("notice.list"),run:() => {
      void router.push({name:"mobile-transfers",query:{token:route.query.token,task:receipt.id}});
    }},
  });
});
watch(receiveError, message => {
  if (!message || showReceiveDialog.value || !pendingReceiveTransfer.value) return;
  app.pushToast("warning",t("notice.failed"),message,{
    key:"incoming",action:{label:t("notice.retry"),run:reviewIncoming},
  });
});
const navItems = computed(() => [
  { name: "mobile-send", label: t("client.send"), icon: Send },
  { name: "mobile-transfers", label: t("client.tasks"), icon: ArrowLeftRight },
  { name: "mobile-help", label: t("client.help"), icon: HelpCircle },
] as const);
const hostName = ref("");

const connectionLabel = computed(() => {
  switch (connectionPhase.value) {
    case "pin_entry":
      return t("mobile.pinEntry");
    case "connected":
      return t("mobile.connectedTo", { name: hostName.value || t("mobile.host") });
    case "pending_approval":
      return t("mobile.pendingApproval");
    case "reconnecting":
      return t("mobile.reconnecting");
    case "rejected":
      return t("mobile.rejected");
    case "revoked":
      return t("mobile.revoked");
    case "error":
      return t("mobile.connectionFailed");
    default:
      return isReady.value ? t("mobile.connecting") : t("mobile.initializing");
  }
});

const connectionTone = computed(() => {
  if (connectionPhase.value === "connected") return "online";
  if (["rejected", "revoked", "error"].includes(connectionPhase.value)) return "error";
  return "pending";
});

let lostTimer = 0;
let connected = false;
watch(connectionPhase, phase => {
  const key = "mobile-connection";
  if (phase === "connected") {
    clearTimeout(lostTimer); lostTimer = 0;
    if (!connected && !pendingReceiveTransfer.value) app.pushToast(
      "success",t("notice.connected",{name:hostName.value || t("mobile.host")}),undefined,{key,duration:3000});
    connected=true;
  } else if (phase === "reconnecting" || (phase === "connecting" && connected)) {
    if (lostTimer || !connected) return;
    lostTimer=window.setTimeout(() => {
      lostTimer=0;
      connected=false;
      app.pushToast("info",t("notice.disconnected",{name:hostName.value || t("mobile.host")}),
        t("mobile.reconnecting"),{key,duration:4600});
    },850);
  } else if (["pending_approval","rejected","revoked","error"].includes(phase)) {
    clearTimeout(lostTimer);lostTimer=0;connected=false;
    app.pushToast(phase==="pending_approval" ? "info" : "warning",
      phase==="pending_approval" ? t("notice.waiting") : connectionLabel.value,undefined,{
        key, duration:5500,
        action: {label:t("notice.browse"),run:()=>{void router.push({name:"mobile-send",query:{token:route.query.token}});}},
      });
  } else if (phase === "pin_entry" || phase==="initializing") {
    clearTimeout(lostTimer);lostTimer=0;connected=false;
    app.dismissNotice(key);
  }
});
onBeforeUnmount(() => {
  clearTimeout(lostTimer);
  app.dismissNotice("mobile-connection");
  app.dismissNotice("incoming");
});

const canRequestAccess = computed(() =>
  ["rejected", "revoked"].includes(connectionPhase.value)
);

onMounted(async () => {
  settingsStore.applyTheme();
  try {
    const status = await fetchHostStatus();
    if (status.name) {
      hostName.value = status.name;
    }
  } catch {
    // Keep the default label if the host status cannot be fetched.
  }
});

watch(
  () => route.query.token,
  (token) => {
    void mobileSession.initialize(typeof token === "string" ? token : null);
  },
  { immediate: true }
);

const pinInput = ref("");

async function submitPin() {
  if (sendingPin.value || pinInput.value.length !== 6) return;
  sendingPin.value = true;
  try {
    const ok = await mobileSession.submitPin(pinInput.value);
    if (ok) pinInput.value = "";
  } finally { sendingPin.value = false; }
}

function toggleTheme() {
  const current = settingsStore.getResolvedTheme();
  if (current === "light") {
    settingsStore.setThemeMode("dark");
  } else {
    settingsStore.setThemeMode("light");
  }
}

watch(() => route.name, () => {
  window.scrollTo(0,0);
  closeMenu();
});
function capturePin(event:Event) {
  const input = event.target as HTMLInputElement;
  input.value = input.value.replace(/\D/g,"").slice(0,6);
  pinInput.value = input.value;
}
function retry() {
  if (canRequestAccess.value) void mobileSession.requestAccess();
  else void mobileSession.initialize(typeof route.query.token === "string" ? route.query.token : null);
}
function toggleMenu() {
  showMenu.value = !showMenu.value;
}

function closeMenu() {
  showMenu.value = false;
}
</script>

<template>
  <div class="mobile-layout">
    <header class="client-topbar">
      <div class="client-inner ln-row">
        <RouterLink class="client-brand ln-row" :to="{name:'mobile-send',query:{token:route.query.token}}">
          <AppLogo :size="30"/><strong>{{APP_NAME}}</strong>
        </RouterLink>
        <nav class="client-nav" :aria-label="t('mobile.navigation')">
          <RouterLink v-for="item in navItems" :key="item.name"
            :to="{name:item.name,query:{token:route.query.token}}" class="ln-row"
            :class="{active:item.name===route.name || (reading&&item.name==='mobile-help')}">
            <component :is="item.icon" :size="18"/><span>{{item.label}}</span>
          </RouterLink>
        </nav>
        <div class="client-status ln-row" :title="connectionLabel">
          <i :data-tone="connectionTone"/><span class="ln-trunc">{{connectionLabel}}</span>
        </div>
        <div class="ln-row client-actions">
          <button class="ln-icon-btn" :aria-label="t('mobile.toggleTheme')" :title="t('mobile.toggleTheme')" @click="toggleTheme">
            <Sun v-if="settingsStore.getResolvedTheme() === 'dark'" :size="18"/><Moon v-else :size="18"/>
          </button>
          <button class="ln-icon-btn" :aria-label="t('mobile.menu')" :aria-expanded="showMenu" @click="toggleMenu"><Menu :size="19"/></button>
        </div>
      </div>
    </header>
    <AppDialog :open="showMenu" size="sm" labelled-by="mobile-menu-title" @close="closeMenu">
      <div class="client-menu">
        <div class="ln-row">
          <h2 class="ln-title ln-grow" id="mobile-menu-title">{{t("mobile.menu")}}</h2>
          <button class="ln-icon-btn" :aria-label="t('mobile.closeMenu')" @click="closeMenu"><X :size="18"/></button>
        </div>
        <div class="identity ln-row">
          <DeviceArt type="desktop" :offline="connectionTone!=='online'"/>
          <div class="ln-grow">
            <strong class="ln-trunc">{{hostName || t('mobile.host')}}</strong>
            <p class="ln-sub">{{connectionLabel}}</p>
          </div>
        </div>
        <div class="language">
          <h3 class="ln-row"><Languages :size="17"/>{{t("language.title")}}</h3>
          <div role="group" :aria-label="t('language.title')">
            <button v-for="lang in (['zh-CN','en-US'] as const)" :key="lang" :aria-pressed="locale===lang" @click="setLocale(lang)">
              {{lang==='zh-CN'?'简体中文':'English'}}
            </button>
          </div>
        </div>
        <RouterLink class="ln-row extra" :to="{name:'mobile-help',query:{token:route.query.token}}" @click="closeMenu">
          <HelpCircle :size="17"/><span class="ln-grow">{{t("nav.help")}}</span><ChevronRight :size="15"/>
        </RouterLink>
        <RouterLink class="ln-row extra" :to="{name:'mobile-legal',query:{token:route.query.token},params:{documentType:'terms'}}" @click="closeMenu">
          <Scale :size="17"/><span class="ln-grow">{{t("mobile.legalInfo")}}</span><ChevronRight :size="15"/>
        </RouterLink>
      </div>
    </AppDialog>
    <main class="mobile-content">
      <section v-if="locked" class="ln-page access">
        <div class="ln-panel stage">
          <div class="ln-figure join-figure">
            <DeviceArt :type="self.deviceType" :platform="self.platform"/>
            <div class="signal" :class="{waiting:connectionTone==='pending'}"><i/><i/><i/></div>
            <DeviceArt type="desktop" :offline="connectionTone==='error'"/>
          </div>
          <div class="join-copy">
            <template v-if="connectionPhase==='pin_entry'">
              <h1>{{t("client.pair")}}</h1>
              <p>{{t("mobile.pinHint")}}</p>
              <form class="pin-entry-box" @submit.prevent="submitPin">
                <input :value="pinInput" @input="capturePin" inputmode="numeric" autocomplete="one-time-code" pattern="[0-9]{6}"
                  class="pin-entry-input" :aria-label="t('mobile.pinPlaceholder')" placeholder="000000"/>
                <AppButton type="submit" :disabled="pinInput.length!==6" :loading="sendingPin">{{t("mobile.pinSubmit")}}<ArrowRight :size="16"/></AppButton>
              </form>
            </template>
            <template v-else>
              <h1>{{connectionPhase==='pending_approval' ? t('client.waiting') : connectionLabel}}</h1>
              <p v-if="connectionPhase==='pending_approval'">{{t("client.approval")}}</p>
              <p v-if="canRequestAccess">{{t("mobile.accessRequired")}}</p>
            </template>
            <p class="client-error" role="alert" v-if="connectionError">{{connectionError}}</p>
            <div v-if="canRequestAccess||connectionPhase==='error'" class="retry-access">
              <AppButton @click="retry"><RefreshCw :size="16"/>{{t(canRequestAccess?'mobile.requestAccess':'client.again')}}</AppButton>
              <AppButton variant="secondary" @click="mobileSession.initialize(null)">{{t('client.newCode')}}</AppButton>
            </div>
            <div class="access-foot ln-row">
              <ShieldCheck :size="16"/><span>{{t("link.safe")}}</span>
            </div>
          </div>
        </div>
      </section>
      <div v-show="!locked">
        <button v-if="pendingReceiveTransfer && !showReceiveDialog" class="inbox-entry ln-row" type="button" @click="reviewIncoming">
          <Inbox :size="18"/><span class="ln-trunc ln-grow">{{receiveTitle}}</span>
          <strong>{{t(mobileSession.isReceiving?'notice.progress':'notice.receive')}}</strong><ChevronRight :size="15"/>
        </button>
        <p class="client-error ln-row" v-if="failed && !reading"><span class="ln-grow">{{t("client.unknown")}}</span><button class="ln-link" @click="refresh">{{t('client.retry')}}</button></p>
        <p class="client-error" v-if="receiveError" role="alert">{{receiveError}}</p>
        <RouterView v-slot="{ Component }">
          <KeepAlive include="MobileSendPage"><component :is="Component"/></KeepAlive>
        </RouterView>
      </div>
    </main>
    <ReceiveRequestDialog
      :visible="showReceiveDialog" :transfer="pendingReceiveTransfer"
      :downloads="mobileSession.receiveDownloads" :receiving="mobileSession.isReceiving"
      @accept="mobileSession.acceptIncomingTransfer" @reject="mobileSession.rejectIncomingTransfer"
      @retry-file="mobileSession.retryDownloadFile" @close="minimizeIncoming" :error="receiveError"
    />
  </div>
</template>

<style scoped>
.inbox-entry {width:100%;background:var(--color-brand-primary-soft);border:none;color:var(--color-text-brand);border-radius:var(--radius-md);
  padding:12px 14px;font-size:var(--text-sm);cursor:pointer;text-align:left;margin-bottom:16px;min-height:46px;gap:8px;}
.inbox-entry svg,.inbox-entry strong {flex:none;}
.inbox-entry strong {font-weight:600;}
.mobile-layout {min-height:100dvh;--client-max:1136px;--client-edge:clamp(16px,4vw,42px);--client-bar:0px;}
.client-topbar {position:sticky;top:0;z-index:30;background:color-mix(in srgb,var(--color-surface-card) 95%,transparent);backdrop-filter:blur(14px);border-bottom:1px solid var(--color-border);}
.client-inner {margin:auto;max-width:var(--client-max);padding:0 var(--client-edge);min-height:62px;gap:20px;}
.client-brand,.client-nav a,.extra {text-decoration:none;color:var(--color-text-primary);}
.client-brand {letter-spacing:-.55px;gap:8px;font-size:var(--text-lg);flex:none;}
.client-brand strong {font-weight:720;}
.client-status {margin-left:auto;font-size:var(--text-sm);min-width:0;color:var(--color-text-secondary);gap:7px;}
.client-status i {width:7px;height:7px;border-radius:100%;background:var(--color-state-warning);flex:none;}
.client-status i[data-tone=online] {background:var(--color-state-success);}
.client-status i[data-tone=error] {background:var(--color-state-error);}
.client-actions {gap:1px;}
.client-actions button,.client-menu .ln-icon-btn {width:39px;height:39px;}
.client-nav {display:flex;align-items:center;gap:5px;flex:none;}
.client-nav a {min-height:38px;font-weight:var(--weight-medium);color:var(--color-text-secondary);border-radius:var(--radius-md);padding:7px 14px;gap:8px;}
.client-nav a:hover {background:var(--color-hover);}
.client-nav a.active {color:var(--color-text-brand);background:var(--color-selected);font-weight:var(--weight-semibold);}
.mobile-content {max-width:var(--client-max);margin:auto;padding:24px var(--client-edge) calc(28px + var(--client-bar) + env(safe-area-inset-bottom));}
.client-menu {padding:18px 20px;overflow:auto;overscroll-behavior:contain;}
.identity {margin:14px 0 20px;padding:15px;background:var(--color-brand-primary-soft);border-radius:var(--radius-lg);gap:13px;}
.identity strong {font-size:var(--text-md);}
.identity .ln-sub {overflow-wrap:anywhere;margin-top:4px;}
.language {padding-bottom:19px;}
.language h3 {font-size:var(--text-base);font-weight:var(--weight-medium);}
.language>div {display:flex;gap:4px;margin-top:10px;padding:4px;background:var(--color-surface-inset);border-radius:var(--radius-md);}
.language button {flex:1;padding:10px;border:0;border-radius:var(--radius-sm);cursor:pointer;background:transparent;color:var(--color-text-secondary);}
.language button[aria-pressed=true] {color:var(--color-text-brand);background:var(--color-surface-card);font-weight:var(--weight-semibold);box-shadow:var(--shadow-sm);}
.extra {padding:15px 1px;border-top:1px solid var(--color-border);min-height:50px;}
.extra svg {color:var(--color-text-secondary);}
.extra:hover {color:var(--color-text-brand);}
.client-error {padding:12px 15px;line-height:1.7;margin-bottom:14px;border-radius:var(--radius-md);background:var(--color-state-error-soft);color:var(--color-state-error);overflow-wrap:anywhere;}
.access {max-width:477px;margin:clamp(0px,6vh,55px) auto 0;}
.stage {overflow:hidden;}
.join-figure {display:flex;align-items:center;justify-content:center;gap:14px;padding:30px 18px;border-bottom:1px solid var(--color-border);}
.join-figure .device-art {width:80px;height:80px;}
.signal {display:flex;gap:9px;}
.signal i {width:5px;height:5px;border-radius:50%;background:var(--color-brand-primary);}
.join-copy {padding:26px;text-align:center;}
.join-copy h1 {font-size:var(--text-xl);line-height:1.3;letter-spacing:-.03em;}
.join-copy p:not(.client-error) {font-size:var(--text-base);line-height:1.8;color:var(--color-text-secondary);margin-top:12px;}
.join-copy .client-error {margin-top:14px;}
.pin-entry-box {display:flex;align-items:stretch;gap:10px;margin-top:23px;}
.pin-entry-input {min-width:0;width:100%;height:49px;padding:0 8px 0 14px;border:1px solid var(--color-border-strong);border-radius:var(--radius-md);text-align:center;color:var(--color-text-primary);background:var(--color-surface-page);font:600 22px var(--font-mono);letter-spacing:.24em;}
.pin-entry-input:focus {outline:3px solid var(--color-ring);border-color:var(--color-border-focus);}
.pin-entry-box .app-btn,.retry-access .app-btn {height:auto;min-height:44px;flex:none;}
.access-foot {justify-content:center;color:var(--color-text-secondary);font-size:var(--text-sm);margin-top:22px;line-height:1.65;text-align:left;}
.access-foot svg {flex:none;color:var(--color-text-brand);}
.retry-access {display:flex;gap:12px;flex-wrap:wrap;justify-content:center;margin-top:12px;}
@media(max-width:790px){
 .mobile-layout {--client-bar:64px;}
 .client-inner {min-height:55px;gap:10px;padding-inline:max(12px,env(safe-area-inset-left));}
 .client-brand {font-size:var(--text-md);gap:6px;}.client-brand img {width:26px;height:26px;}
 .client-status {font-size:var(--text-xs);margin-left:auto;gap:5px;}
 .client-actions {gap:0;}
 .client-nav {position:fixed;inset:auto 0 env(safe-area-inset-bottom) 0;width:100%;justify-content:center;height:var(--client-bar);padding:6px 12px;background:var(--color-surface-card);border-top:1px solid var(--color-border);box-shadow:0 -4px 20px #092b5605;}
 .client-nav::after {content:"";position:absolute;left:0;right:0;top:100%;height:env(safe-area-inset-bottom);background:inherit;}
 .client-nav a {flex:1;max-width:175px;justify-content:center;min-height:50px;flex-direction:column;padding:2px 5px;gap:3px;font-size:var(--text-xs);border-radius:var(--radius-md);}
 .client-nav a svg {width:20px;height:20px;}
 .client-nav a.active {background:none;}
 .client-nav a.active::before {content:"";position:absolute;top:-1px;height:2px;width:30px;border-radius:1px;background:var(--color-brand-primary);}
 .client-topbar {backdrop-filter:none;background:var(--color-surface-card);}
 .mobile-content {padding-top:15px;}
 .join-copy {padding:22px 18px;}
 .join-figure {padding-block:22px;}
}
@media(max-width:360px) {.client-brand strong {display:none;}.pin-entry-box {flex-direction:column;}}
@media(prefers-reduced-motion:no-preference){
 .client-nav a.active svg {animation:mark .32s cubic-bezier(.15,.77,.3,1.26);}
 .signal.waiting i {animation:breathe 1.6s infinite ease-in-out;}
 .signal.waiting i:nth-child(2){animation-delay:.14s;}
 .signal.waiting i:nth-child(3){animation-delay:.28s;}
 .client-nav a {transition:color var(--transition-fast),background var(--transition-fast);}
 .client-nav a:active svg {transform:scale(.9);}
}
@keyframes breathe {0%,75%,100%{opacity:.3;transform:none;}40%{opacity:1;transform:translateY(-3px);}}
@keyframes mark {from{opacity:.4;transform:scale(.88) translateY(2px);}to{opacity:1;transform:none;}}
</style>
