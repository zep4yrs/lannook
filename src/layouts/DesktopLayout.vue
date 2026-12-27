<script setup lang="ts">
import { computed, onMounted, onUnmounted, provide, ref, nextTick } from "vue";
import { RouterLink, RouterView } from "vue-router";
import {
  Home,
  ArrowLeftRight,
  Download,
  Monitor,
  Settings,
  HelpCircle,
  Wifi, QrCode, Orbit,
} from "lucide-vue-next";
import { useAppStore } from "../stores/app";
import { useDevicesStore } from "../stores/devices";
import { useTransfersStore } from "../stores/transfers";
import { useSettingsStore } from "../stores/settings";
import ThemeToggle from "../components/common/ThemeToggle.vue";
import AppLogo from "../components/common/AppLogo.vue";
import ConfirmDialog from "../components/common/ConfirmDialog.vue";
import ConnectDevicePanel from "../components/overlays/ConnectDevicePanel.vue";
import { usePeerNotices } from "@/composables/usePeerNotices";
import { useActivityNotices } from "@/composables/useActivityNotices";
import WindowCaption from "../components/common/WindowCaption.vue";
import { openConnectPanelKey } from "../composables/useConnectPanel";
import { wsClient } from "@/services/websocket";
import { useLocale } from "@/i18n";
import { APP_NAME } from "@/config/brand";
import { detectDesktopPlatform, isDesktopShell } from "@/utils/platform";
import { staggerIn } from "@/utils/motion";

const appStore = useAppStore();
const devicesStore = useDevicesStore();
const transfersStore = useTransfersStore();
const settingsStore = useSettingsStore();
const { t } = useLocale();

// ─── Per-platform shell chrome ─────────────────────────────────────────
// macOS: traffic lights overlay the unified toolbar (HIG); Windows/Linux:
// decorations disabled, Fluent-style caption buttons sit at the far right.
// Web builds share the same single-row shell without window controls.
const platform = detectDesktopPlatform();
const inTauriShell = isDesktopShell(platform);
const showCaption = inTauriShell && platform !== "mac";

const showConnectPanel = ref(false);
const trigger = ref<HTMLButtonElement>();
const panel = ref<HTMLElement>();
let openedFrom: HTMLElement | null = null;
function closeConnectPanel() {
  if (!showConnectPanel.value) return;
  const restore = panel.value?.contains(document.activeElement);
  showConnectPanel.value = false;
  if (restore) {
    const target = openedFrom?.isConnected ? openedFrom : trigger.value;
    void nextTick(() => target?.focus({preventScroll:true}));
  }
}
function handleEscape(event:KeyboardEvent) {
  if (event.defaultPrevented || event.key !== "Escape" || !showConnectPanel.value) return;
  if (document.querySelector('[role="dialog"],[role="alertdialog"]')) return;
  closeConnectPanel();
}

function dismissOutside(event: Event) {
  if (!showConnectPanel.value || !(event.target instanceof Node)) return;
  if (trigger.value?.contains(event.target) || panel.value?.contains(event.target)) return;
  // Keep the user's new focus when leaving the disclosure.
  showConnectPanel.value = false;
}
useActivityNotices();
const peer=usePeerNotices();
const requests = computed(() => devicesStore.pendingApprovals);

function refreshDevicesAfterSocketConnect() {
  void devicesStore.fetchDevices();
}

// anime.js choreography: after the CSS fade completes, stagger the page's
// top-level blocks upward (animejs.com v4 — MIT).
function resetPageScroll(el: Element) {
  const scroller = el.closest(".shell-content");
  if (scroller) scroller.scrollTop = 0;
}

function onPageEntered(el: Element) {
  staggerIn(el.querySelectorAll(":scope > *"), { gap: 55, distance: 12 });
}

const emit = defineEmits<{
  (e: "connect-device"): void;
}>();

onMounted(async () => {
  window.addEventListener("keydown",handleEscape);
  document.addEventListener("pointerdown", dismissOutside, true);
  document.addEventListener("focusin", dismissOutside);
  await appStore.initialize();
  await settingsStore.fetchSettings();
  // Subscribe before opening the socket. Otherwise a phone that reconnects
  // during startup can emit its approval request before the desktop listens.
  devicesStore.setupWebSocketListeners();
  transfersStore.setupWebSocketListeners();
  wsClient.on("connected", refreshDevicesAfterSocketConnect);
  appStore.setupConnectionMonitor();
  await appStore.startServer();
  appStore.connectWebSocket();
  await devicesStore.fetchDevices();
  await transfersStore.fetchTransfers();
});

onUnmounted(() => {
  window.removeEventListener("keydown",handleEscape);
  document.removeEventListener("pointerdown", dismissOutside, true);
  document.removeEventListener("focusin", dismissOutside);
  wsClient.off("connected", refreshDevicesAfterSocketConnect);
});

function openConnectPanel() {
  openedFrom = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const keyboard = openedFrom?.matches(":focus-visible");
  showConnectPanel.value = true;
  if (keyboard) void nextTick(() => panel.value?.querySelector<HTMLElement>(".close-btn")?.focus({preventScroll:true}));
}

// audit-13: stopping the service kills in-flight transfers, so warn first.
const stopServiceConfirmVisible = ref(false);
const activeTransferCount = computed(() => transfersStore.activeTransfers.length);

function handleServiceToggle() {
  if (appStore.serverRunning && activeTransferCount.value > 0) {
    stopServiceConfirmVisible.value = true;
    return;
  }
  void appStore.toggleServer();
}

function confirmStopService() {
  stopServiceConfirmVisible.value = false;
  void appStore.toggleServer();
}

// Let nested pages (e.g. HomePage) open the connect panel
provide(openConnectPanelKey, openConnectPanel);

function handleConnectDevice() {
  if (showConnectPanel.value) closeConnectPanel();
  else openConnectPanel();
  emit("connect-device");
}

const navItems = computed(() => [
  { label: t("nav.home"), icon: Home, path: "/" },
  { label: t("nav.transfers"), icon: ArrowLeftRight, path: "/transfers" },
  { label: t("nav.received"), icon: Download, path: "/received" },
  { label: t("nav.devices"), icon: Monitor, path: "/devices" },
  ...(inTauriShell ? [{ label: t("nav.peer"),icon:Orbit,path:"/peer" }] : []),
]);
</script>

<template>
  <div class="shell" :data-platform="platform">
    <!-- ─── Unified single-row toolbar: brand · nav · actions · caption ─── -->
    <header class="toolbar" data-tauri-drag-region>
      <div class="toolbar-left" data-tauri-drag-region>
        <RouterLink to="/" class="brand" :title="`${APP_NAME} ${t('nav.home')}`" aria-label="LanNook">
          <AppLogo :size="32" /><strong>{{ APP_NAME }}</strong>
        </RouterLink>

        <nav class="nav-tabs" :aria-label="t('mobile.navigation')">
          <RouterLink
            v-for="item in navItems"
            :key="item.path"
            :to="item.path === '/devices' && requests.length ? {name:'devices',query:{device:requests[0].id}} : item.path"
            :aria-label="item.label+(item.path==='/devices' && requests.length ? ' · '+t('notice.requestCount',{count:requests.length}) : '')" :title="item.label"
            class="nav-tab"
            exact-active-class="nav-tab--active"
          >
            <component :is="item.icon" :size="15" />
            <span>{{ item.label }}</span>
            <b v-if="item.path==='/peer' && (peer.pending.length || peer.phase==='review')" class="pending-badge">{{peer.pending.length||1}}</b>
            <i v-else-if="item.path==='/peer' && peer.phase==='ready'" class="peer-online" :title="peer.snapshot.partner"></i>
            <b v-if="item.path==='/devices' && requests.length" class="pending-badge">{{requests.length}}</b>
          </RouterLink>
        </nav>
      </div>

      <div class="toolbar-right">
        <span v-if="appStore.networkName" class="network-badge" :title="appStore.networkName"><Wifi :size="14" />{{ appStore.networkName }}</span>

        <div class="service-pill"><span class="status-indicator" :title="appStore.serverRunning ? t('app.running') : t('app.stopped')">
          <span
            class="status-dot"
            :class="appStore.serverRunning ? 'status-dot--running' : 'status-dot--stopped'"
          ></span>
        </span>

        <button class="service-toggle-btn" :title="t('peer.statusHint')" type="button" @click="handleServiceToggle">
          {{ appStore.serverRunning ? t("app.stopService") : t("app.startService") }}
        </button>

        </div>
        <button ref="trigger" class="btn-primary" type="button" :aria-expanded="showConnectPanel" aria-controls="connection-options" @click="handleConnectDevice">
          <QrCode :size="15" />{{ t("app.connectDevice") }}
        </button>

        <div ref="panel" class="connect-anchor">
          <ConnectDevicePanel :visible="showConnectPanel" @close="closeConnectPanel" />
        </div>
        <ThemeToggle />

        <RouterLink to="/help" class="icon-btn icon-btn--link" :title="t('nav.help')" :aria-label="t('nav.help')">
          <HelpCircle :size="16" />
        </RouterLink>

        <RouterLink to="/settings" class="icon-btn icon-btn--link" :title="t('nav.settings')" :aria-label="t('nav.settings')">
          <Settings :size="16" />
        </RouterLink>

        <WindowCaption v-if="showCaption" />
      </div>
    </header>

    <main class="shell-content">
      <div class="content-wrapper">
        <RouterView v-slot="{ Component }">
          <Transition name="page" mode="out-in" @enter="resetPageScroll" @after-enter="onPageEntered">
            <component :is="Component" />
          </Transition>
        </RouterView>
      </div>
    </main>

    <ConfirmDialog
      :visible="stopServiceConfirmVisible"
      :title="t('app.stopServiceConfirmTitle')"
      :description="t('app.stopServiceConfirmDescription', { count: activeTransferCount })"
      :confirm-label="t('app.stopService')"
      tone="danger"
      @confirm="confirmStopService"
      @cancel="stopServiceConfirmVisible = false"
    />
  </div>
</template>

<style scoped>
.shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  overflow: hidden;
}

/* ─── Unified toolbar ─── */
.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  height: var(--topbar-height);
  padding: 0 8px 0 14px;
  flex-shrink: 0;
  background: color-mix(in srgb, var(--color-surface-card) 82%, transparent);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-bottom: 1px solid var(--color-border);
  z-index: var(--z-sticky);
}

.toolbar-left {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.brand {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border-radius: var(--radius-md);
  flex-shrink: 0;
  transition: background var(--transition-fast);
}
.brand:hover { background: var(--color-hover); }

/* ─── Top navigation tabs ─── */
.nav-tabs {
  display: flex;
  align-items: center;
  gap: 2px;
  min-width: 0;
}

.nav-tab {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 36px;
  padding: 0 13px;
  border-radius: var(--radius-md);
  color: var(--color-text-secondary);
  font-size: var(--text-sm);
  white-space: nowrap;
  text-decoration: none;
  transition: background var(--transition-fast), color var(--transition-fast);
}

.nav-tab:hover {
  background: var(--color-hover);
  color: var(--color-text-primary);
}

.nav-tab--active {
  color: var(--color-brand-primary);
  background: var(--color-brand-primary-soft);
  font-weight: var(--weight-medium);
}

/* ─── Right action cluster ─── */
.toolbar-right {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-right: 4px;
}

.network-badge {
  font-size: var(--text-xs);
  color: var(--color-text-brand);
  background: var(--color-brand-primary-soft);
  padding: 3px 9px;
  border-radius: var(--radius-full);
  font-weight: var(--weight-medium);
  max-width: 160px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-indicator { display: inline-flex; align-items: center; }

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: var(--radius-full);
}

.status-dot--running {
  background: var(--color-state-success);
  box-shadow: 0 0 0 2px var(--color-state-success-soft);
}

.status-dot--stopped {
  background: var(--color-text-tertiary);
}

.service-toggle-btn {
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  background: var(--color-surface-card);
  color: var(--color-text-brand);
  padding: 5px 10px;
  font-size: var(--text-xs);
  cursor: pointer;
  white-space: nowrap;
}

.service-toggle-btn:hover {
  background: var(--color-hover);
  border-color: var(--color-brand-primary);
}

.device-count-badge {
  font-size: var(--text-xs);
  color: var(--color-text-secondary);
  background: var(--color-surface-inset);
  padding: 3px 8px;
  border-radius: var(--radius-full);
  white-space: nowrap;
}

.btn-primary {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 14px;
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
  color: #fff;
  background: var(--color-brand-primary);
  border: none;
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background var(--transition-fast);
  white-space: nowrap;
}

.btn-primary:hover {
  background: var(--color-brand-primary-hover);
}

.btn-primary:active {
  background: var(--color-brand-primary-active);
}

.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  border-radius: var(--radius-md);
  background: transparent;
  color: var(--color-text-tertiary);
  cursor: pointer;
  text-decoration: none;
  transition: background var(--transition-fast), color var(--transition-fast);
}

.icon-btn:hover {
  background: var(--color-hover);
  color: var(--color-text-secondary);
}

.icon-btn--link { text-decoration: none; }

/* Windows/Linux builds pull the caption flush against the window edge. */
.shell[data-platform="windows"] .toolbar-right,
.shell[data-platform="linux"] .toolbar-right {
  padding-right: 0;
  margin-right: -8px;
}

/* Narrow windows: badges yield first, then tab labels compress. */
@media (max-width: 1220px) {
  .network-badge,
  .device-count-badge { display: none; }
}
@media (max-width: 1040px) {
  .nav-tab { padding: 0 9px; }
  .nav-tab span { display: none; }
  .nav-tab { gap: 0; }
}

/* ─── Content ─── */
.shell-content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}

.content-wrapper {
  max-width: var(--content-max-width);
  margin: 0 auto;
  padding: clamp(17px,2.1vw,30px) clamp(22px,3.3vw,44px);
}

/* ─── Page transition (board.json motion tiers) ─── */
.page-enter-active {
  transition: opacity 200ms cubic-bezier(0.16, 1, 0.3, 1),
    transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
}
.page-leave-active {
  transition: opacity 140ms cubic-bezier(0.4, 0, 1, 1);
}
.page-enter-from {
  opacity: 0;
  transform: translateY(8px);
}
.page-leave-to {
  opacity: 0;
}
@media (prefers-reduced-motion: reduce) {
  .page-enter-active,
  .page-leave-active { transition-duration: 1ms; }
}

.brand { width:auto; gap:8px; padding:0 8px 0 2px; color:var(--color-text-primary);
  font-size:var(--text-lg); text-decoration:none; letter-spacing:-.65px; }
.brand strong {font-weight:720;}
.brand::after { content:""; height:20px; border-right:1px solid var(--color-border); margin-left:11px; }
.network-badge,.service-pill,.btn-primary { display:inline-flex; align-items:center; gap:7px; white-space:nowrap; }
.network-badge { color:var(--color-text-secondary); background:transparent; font-weight:var(--weight-normal); }
.network-badge svg { flex:none; color:var(--color-text-secondary); }
.service-pill { gap:2px; border:1px solid var(--color-border); background:var(--color-surface-card);
  padding:0 4px 0 9px; border-radius:var(--radius-md); }
.service-toggle-btn { border:0; background:none; color:var(--color-text-secondary); padding-inline:6px; height:31px; }
.service-toggle-btn:hover { color:var(--color-text-brand); background:var(--color-selected); }
.nav-tab--active { color:var(--color-text-brand); font-weight:var(--weight-semibold); }
@media (max-width:1270px) { .network-badge {display:none;} }
@media (max-width:1120px) { .toolbar-right {gap:5px;} .nav-tab {padding-inline:9px;} }
@media (max-width:940px) { .brand strong,.brand::after{display:none;} }
@media (max-width:820px) { .brand{padding:0;} .toolbar,.toolbar-left,.toolbar-right{gap:4px;} .nav-tab{padding-inline:7px;} }
@media (prefers-reduced-motion:no-preference) {
  .brand img,.nav-tab svg {transition:transform var(--transition-spring);}
  .brand:hover img {transform:rotate(-7deg) translateY(-1px);}
  .nav-tab:active svg {transform:scale(.87);}
  .nav-tab--active svg {animation:nav-land .36s cubic-bezier(.28,.72,.26,1.24);}
}
@keyframes nav-land {from{transform:translateY(-3px) scale(.85);}to{transform:none;}}

.pending-badge {display:grid;place-items:center;min-width:17px;height:17px;border-radius:9px;padding-inline:4px;background:var(--color-brand-primary);color:#fff;font-size:11px;font-weight:600;}
.connect-anchor {display:contents;}
.shell-content {min-width:0;overscroll-behavior:contain;}
.btn-primary[aria-expanded=true] {background:var(--color-brand-primary-deep);}
.nav-tab {position:relative;}
.nav-tab svg,.toolbar-right svg {flex:none;}
@media (max-width:1290px) {
   .nav-tab:lang(en) span {display:none;}
   .nav-tab:lang(en) {gap:0;}
}
.peer-online { width:6px;height:6px;border-radius:50%;background:var(--color-state-success);position:absolute;right:4px;top:4px; }
@media (max-width:1390px) {.network-badge {display:none;}}
@media (max-width:1170px) {.nav-tab {padding-inline:8px;} .nav-tabs {gap:1px;}}
@media (max-width:1080px) {.nav-tab span { display:none; } .nav-tab {gap:0;min-width:32px;justify-content:center;}}
</style>
