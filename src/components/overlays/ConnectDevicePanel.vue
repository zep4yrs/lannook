<script setup lang="ts">
import { computed, onUnmounted, shallowRef, watch } from "vue";
import { Check, ChevronDown, Copy, LoaderCircle, RefreshCw, Wifi, X, ShieldCheck, Monitor, Radio, Link2, ArrowRight, SlidersHorizontal } from "lucide-vue-next";
import { RouterLink } from "vue-router";
import DeviceArt from "@/components/common/DeviceArt.vue";
import { useDevicesStore } from "@/stores/devices";
import { useAppStore } from "@/stores/app";
import { useSettingsStore } from "@/stores/settings";
import { useConnectionDiagnostics } from "@/composables/useConnectionDiagnostics";
import { useLocale } from "@/i18n";
import { configureWindowsFirewall } from "@/services/tauri";
import ConnectionDiagnosticsPanel from "./ConnectionDiagnosticsPanel.vue";
import ConnectionAddressPicker from "./ConnectionAddressPicker.vue";
import AppButton from "@/components/ui/AppButton.vue";
import AppSwitch from "@/components/ui/AppSwitch.vue";

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();

const appStore = useAppStore();
const settingsStore = useSettingsStore();
const devices = useDevicesStore();
const alreadyHere = shallowRef(new Set<string>());
const arrival = computed(() => devices.pendingApprovals[0] ??
  devices.devices.find(d => d.online && d.approved && !alreadyHere.value.has(d.id)));
const displayAddress = computed(() => joinAddress.value.replace(/^http:\/\//, ""));
function revealDetails(event: Event) {
  const group = event.target as HTMLDetailsElement;
  if (!group.open) return;
  const panel = group.parentElement;
  if (!panel) return;
  for (const other of panel.querySelectorAll<HTMLDetailsElement>("details.conn-more")) {
    if (other !== group) other.open = false;
  }
  const below = group.getBoundingClientRect().bottom - panel.getBoundingClientRect().bottom + 14;
  if (below > 0) panel.scrollBy({top:Math.min(below,group.offsetTop-10-panel.scrollTop),
    behavior:matchMedia("(prefers-reduced-motion: reduce)").matches ? "instant" : "smooth"});
}
const { t } = useLocale();
const {
  diagnostics,
  loading: diagnosticsLoading,
  error: diagnosticsError,
  refresh: refreshDiagnostics,
} = useConnectionDiagnostics();

const copiedField = shallowRef<string | null>(null);
const settingPending = shallowRef(false);
const firewallPending = shallowRef(false);
let panelRefresh: Promise<void> | null = null;

const completeLanUrl = computed(() => {
  if (!appStore.serverRunning) return null;
  return appStore.qrCode?.url || null;
});

const mdnsUrl = computed(() => {
  const info = appStore.connectionInfo;
  if (
    !appStore.serverRunning
    || !info?.localDomain
    || !info.token
    || appStore.selectedConnectionIp !== info.ip
  ) return null;
  return `http://${info.localDomain}:${info.port}/mobile?token=${encodeURIComponent(info.token)}`;
});

const receiveFolder = computed(() => settingsStore.receiveFolder || appStore.connectionInfo?.receiveFolder || null);
const refreshingPin = shallowRef(false);
const joinAddress = computed(() => completeLanUrl.value?.split("?")[0] || "");
const qrImage = computed(() => {
  const svg = appStore.qrCode?.svg;
  return svg && appStore.serverRunning ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}` : "";
});
let clearFeedback = 0;
onUnmounted(() => clearTimeout(clearFeedback));

const pairingPin = computed(() => appStore.connectionInfo?.pin || null);

async function refreshPin() {
  if (refreshingPin.value) return;
  refreshingPin.value = true;
  try {
    if (!await appStore.refreshPairingPinCode()) appStore.pushToast("error", t("link.pinFail"));
  } finally { refreshingPin.value = false; }
}

async function refreshPanelData() {
  if (panelRefresh) return panelRefresh;
  panelRefresh = (async () => {
    await appStore.refreshConnectionData();
    // Auto-generate a pairing PIN the first time the panel opens.
    if (appStore.serverRunning && !appStore.connectionInfo?.pin) {
      await appStore.refreshPairingPinCode();
    }
    await refreshDiagnostics(appStore.selectedConnectionIp || undefined);
  })().finally(() => {
    panelRefresh = null;
  });
  return panelRefresh;
}

watch(
  () => props.visible,
  (visible, _previous, onCleanup) => {
    if (!visible) return;
    alreadyHere.value = new Set(devices.devices.filter(d => d.online && d.approved).map(d => d.id));
    copiedField.value = null;
    void refreshPanelData();
    const timer = window.setInterval(async () => {
      const previousIp = appStore.selectedConnectionIp;
      await appStore.refreshConnectionData({ silent: true });
      if (previousIp !== appStore.selectedConnectionIp) {
        await refreshDiagnostics(appStore.selectedConnectionIp || undefined);
      }
    }, 3000);
    onCleanup(() => window.clearInterval(timer));
  }, {immediate:true}
);

async function toggleRequireConfirm(value: boolean) {
  if (settingPending.value) return;
  settingPending.value = true;
  try { await settingsStore.setRequireApproval(value); }
  finally { settingPending.value = false; }
}

async function start() {
  await appStore.startServer();
  if (appStore.serverRunning) await refreshPanelData();
}

async function copyToClipboard(text: string | null, field: string) {
  if (!text) return;
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
    } else {
      const textarea = document.createElement("textarea");
      textarea.value = text;
      textarea.style.position = "fixed";
      textarea.style.opacity = "0";
      document.body.appendChild(textarea);
      try {
        textarea.select();
        if (!document.execCommand("copy")) throw new Error(t("connect.copyFailed"));
      } finally { textarea.remove(); }
    }
    copiedField.value = field;
    clearTimeout(clearFeedback);
    clearFeedback = window.setTimeout(() => {
      if (copiedField.value === field) copiedField.value = null;
    }, 2000);
  } catch (error) {
    appStore.pushToast(
      "error",
      t("connect.copyFailed"),
      error instanceof Error ? error.message : undefined
    );
  }
}

async function selectAddress(ip: string) {
  try {
    await appStore.selectConnectionAddress(ip);
    await refreshDiagnostics(ip);
  } catch (error) {
    appStore.pushToast(
      "error",
      t("connect.addressPicker.failed"),
      error instanceof Error && error.message === "selected_address_inactive"
        ? t("connect.warning.selected_address_inactive")
        : error instanceof Error ? error.message : undefined
    );
    await appStore.refreshConnectionData();
  }
}

async function configureFirewall() {
  if (firewallPending.value) return;
  firewallPending.value = true;
  try {
    const result = await configureWindowsFirewall();
    if (!result.success) throw new Error(result.error ?? t("connect.diagnostics.firewallConfigureFailed"));
    appStore.pushToast("success", t("connect.diagnostics.firewallConfigured"));
    await refreshDiagnostics(appStore.selectedConnectionIp || undefined);
  } catch (error) {
    appStore.pushToast(
      "error",
      t("connect.diagnostics.firewallConfigureFailed"),
      error instanceof Error ? error.message : undefined
    );
  } finally {
    firewallPending.value = false;
  }
}
</script>

<template>
  <Transition name="connection-pop">
    <section v-if="visible" id="connection-options" class="panel-inner" aria-labelledby="connect-title">
      <div class="panel-header">
        <span id="connect-title" class="panel-title">{{ t("connect.title") }}</span>
        <span class="current-network" v-if="appStore.serverRunning && appStore.networkName">
          <Wifi :size="14"/><span :title="appStore.networkName">{{appStore.networkName}}</span>
        </span>
        <button class="close-btn" :aria-label="t('connect.close')" @click="emit('close')">
          <X :size="16" />
        </button>
      </div>

      <p v-if="appStore.connectionInfoError" class="panel-error">
        {{ appStore.connectionInfoError }}
      </p>

      <!-- ── ① Primary path: scan + pairing code ── -->
      <div class="stopped" v-if="!appStore.serverRunning">
        <Wifi :size="24"/><p>{{t("link.noService")}}</p>
        <AppButton @click="start">{{t("app.startService")}}</AppButton>
      </div>
      <section class="conn-section" v-else>
        <Transition name="joined">
          <RouterLink v-if="arrival" :key="arrival.id + String(arrival.approved)" class="arrival" @click="emit('close')"
            :to="{name:'devices', query:{device:arrival.id}}">
            <DeviceArt :type="arrival.deviceType" :platform="arrival.platform"/>
            <span>{{arrival.name}}<small>{{t(arrival.approved?'join.ready':'join.new')}}</small></span>
            <strong>{{t(arrival.approved?'join.next':'join.check')}}<ArrowRight :size="14"/></strong>
          </RouterLink>
        </Transition>
        <div class="qr-card">
          <div class="qr-code">
            <img v-if="qrImage" :src="qrImage" class="qr-svg" :alt="t('connect.sectionScan')" />
            <div v-else class="qr-empty">
              <LoaderCircle v-if="appStore.connectionInfoLoading" :size="22" class="spin" />
              <span v-else>
                {{ appStore.serverRunning ? t("connect.qrUnavailable") : t("connect.serviceStopped") }}
              </span>
            </div>
          </div>
          <div class="qr-ways">
            <div class="pair-art" aria-hidden="true">
              <DeviceArt type="desktop" />
              <span><i/><i/><i/></span>
              <DeviceArt type="phone" platform="ios"/>
            </div>
            <h3>{{ t("join.scan") }}</h3>
            <p>{{ t("join.scanHelp") }}</p>
          </div>
        </div>

        <div class="computer-method">
          <div class="method-label">
            <h3><Monitor :size="16" />{{t("join.browser")}}</h3>
            <button type="button" class="link-copy" :title="t('join.copyHint')" :disabled="!completeLanUrl" @click="copyToClipboard(completeLanUrl,'lan')">
              <Check v-if="copiedField === 'lan'" :size="14" /><Link2 v-else :size="15" />
              {{t(copiedField === 'lan'?'link.copied':'join.copyLink')}}
            </button>
          </div>
          <p>{{ t("join.pinHint") }}</p>
          <button class="join-url" type="button" :title="joinAddress" :aria-label="t('link.address')+' '+joinAddress"
            @click="copyToClipboard(joinAddress, 'bare')" :disabled="!joinAddress">
            <span>{{ displayAddress || t('connect.unavailable') }}</span>
            <span class="copied" v-if="copiedField==='bare'"><Check :size="14"/>{{t("link.copied")}}</span>
            <Copy v-else :size="14"/>
          </button>
          <div class="pin-row">
            <div class="pin-info">
              <strong>{{t("connect.pairingPin")}}</strong>
              <small>{{t(pairingPin?'join.lifetime':'link.renew')}}</small>
            </div>
            <output class="pin-value" v-if="pairingPin" :aria-label="pairingPin" :key="pairingPin">
              <span v-for="(digit, i) in pairingPin" :key="i" :style="{'--delay':i*28+'ms'}">{{digit}}</span>
            </output>
            <button class="pin-refresh" type="button" :aria-label="t('connect.pairingPinRefresh')" :title="t('connect.pairingPinRefresh')"
              :disabled="refreshingPin" @click="refreshPin">
              <span v-if="!pairingPin">{{t("link.noPin")}}</span><RefreshCw :class="{spin:refreshingPin}" :size="15"/>
            </button>
          </div>
        </div>
      </section>

      <!-- ── ② Secondary paths: collapsed ── -->
      <details class="conn-more" @toggle="revealDetails">
        <summary class="conn-summary">
          <Wifi :size="16" aria-hidden="true"/>{{ t("join.network") }}
          <ChevronDown :size="14" class="conn-summary__chevron" aria-hidden="true" />
        </summary>
        <div class="conn-more__body">
          <ConnectionAddressPicker
            :addresses="appStore.connectionInfo?.addresses ?? []"
            :selected-ip="appStore.selectedConnectionIp"
            :loading="appStore.connectionInfoLoading"
            @select="selectAddress"
          />

          <div class="copy-row">
            <span class="copy-row__label">{{ t("connect.completeAddress") }}</span>
            <div class="copy-row__value-group">
              <span class="copy-row__value">{{ completeLanUrl ?? t("connect.unavailable") }}</span>
              <button
                class="copy-btn"
                :disabled="!completeLanUrl"
                :aria-label="t('connect.copyCompleteAddress')"
                @click="copyToClipboard(completeLanUrl, 'lan')"
              >
                <Check v-if="copiedField === 'lan'" :size="13" class="copied" />
                <Copy v-else :size="13" />
              </button>
            </div>
          </div>

          <div class="copy-row">
            <span class="copy-row__label">{{ t("connect.mdnsAddress") }}</span>
            <div class="copy-row__value-group">
              <span class="copy-row__value">{{ mdnsUrl ?? t("connect.unavailable") }}</span>
              <button
                class="copy-btn"
                :disabled="!mdnsUrl"
                :aria-label="t('connect.copyMdnsAddress')"
                @click="copyToClipboard(mdnsUrl, 'mdns')"
              >
                <Check v-if="copiedField === 'mdns'" :size="13" class="copied" />
                <Copy v-else :size="13" />
              </button>
            </div>
          </div>

          <p class="note"><ShieldCheck :size="13"/> {{t("link.safe")}}</p>
          <p class="note">{{ t("connect.browserPrivateNetworkWarning") }}</p>
          <p class="note">{{ t("connect.addToHome") }}</p>
        </div>
      </details>

      <!-- ── ③ Settings: collapsed ── -->
      <details class="conn-more" @toggle="revealDetails">
        <summary class="conn-summary">
          <SlidersHorizontal :size="16" aria-hidden="true"/>{{ t("connect.sectionSettings") }}
          <ChevronDown :size="14" class="conn-summary__chevron" aria-hidden="true" />
        </summary>
        <div class="conn-more__body">
          <div class="setting-row">
            <div class="setting-copy">
              <span class="setting-label">{{ t("connect.requireApproval") }}</span>
              <small>{{ t("connect.requireApprovalHint") }}</small>
            </div>
            <AppSwitch
              :model-value="settingsStore.requireApproval"
              :disabled="settingPending"
              :aria-label="t('connect.requireApproval')"
              @update:model-value="toggleRequireConfirm"
            />
          </div>
          <div class="setting-row">
            <span class="setting-label">{{ t("connect.receiveFolder") }}</span>
            <span class="setting-value">{{ receiveFolder ?? t("connect.unavailable") }}</span>
          </div>
        </div>
      </details>

      <!-- ── ④ Diagnostics: collapsed ── -->
      <details class="conn-more" @toggle="revealDetails">
        <summary class="conn-summary">
          <Radio :size="16" aria-hidden="true" />
          {{ t("connect.sectionDiag") }}
          <ChevronDown :size="14" class="conn-summary__chevron" aria-hidden="true" />
        </summary>
        <div class="conn-more__body">
          <ConnectionDiagnosticsPanel
            :diagnostics="diagnostics"
            :loading="diagnosticsLoading"
            :error="diagnosticsError"
            :firewall-pending="firewallPending"
            @retry="refreshPanelData"
            @configure-firewall="configureFirewall"
          />
          <div class="network-badge">
            <Wifi :size="12" />
            <span>{{ appStore.networkName }}</span>
          </div>
        </div>
      </details>
    </section>
  </Transition>
</template>

<style scoped>
.panel-inner {
  position: absolute; top: calc(100% + 7px); right: clamp(12px, 2.4vw, 32px);
  display: flex; flex-direction: column; gap: 0;
  width: min(400px, calc(100vw - 24px));
  max-height: calc(100dvh - var(--topbar-height) - 20px);
  padding: 15px 18px 9px; box-sizing: border-box; overflow: auto;
  border-radius: var(--radius-lg); background: var(--color-surface-card);
  border: 1px solid var(--color-border); box-shadow: var(--shadow-lg);
  overscroll-behavior: contain; transform-origin: 62% top;
  -webkit-app-region: no-drag; scrollbar-width: thin;
}
.panel-inner > * { flex-shrink: 0; }
.link-copy,.stopped {display:flex; align-items:center; justify-content:center; gap:9px;flex-wrap:wrap;}
.stopped {padding:24px 12px; flex-direction:column; font-size:var(--text-sm);}
.link-copy {cursor:pointer; gap:4px; border:0; padding:3px 1px; color:var(--color-text-brand); background:none; font-size:var(--text-xs);font-weight:var(--weight-medium);}
.link-copy:hover {color:var(--color-brand-primary);}
.link-copy:disabled {opacity:.5;cursor:default;}
@media (prefers-reduced-motion:no-preference) {
  .connection-pop-enter-active {transition: transform 185ms cubic-bezier(.18,.8,.27,1), opacity 145ms ease-out;}
  .connection-pop-leave-active {transition: transform 135ms ease-in, opacity 115ms ease-in;pointer-events:none;}
  .connection-pop-enter-from,.connection-pop-leave-to {transform:translateY(-6px) scale(.987);opacity:0;}
}
@media(max-width:400px) {.panel-inner{padding-inline:13px}.pin-card {flex-wrap:wrap;}}

.panel-header { display: flex; align-items: center; gap:12px; margin-bottom:12px; }
.panel-title { margin-right:auto; flex:none; color: var(--color-text-primary); font-size: var(--text-md); font-weight: var(--weight-semibold); }

.close-btn, .copy-btn, .pin-refresh {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--color-text-tertiary);
  cursor: pointer;
}
.close-btn { width: 28px; height: 28px; }
.copy-btn { flex: 0 0 28px; width: 28px; height: 28px; }
.close-btn:hover, .copy-btn:hover:not(:disabled) { background: var(--color-hover); color: var(--color-text-primary); }
.copy-btn:disabled { opacity: 0.35; cursor: default; }
.copied { color: var(--color-state-success); }

.panel-error { margin: 0; padding: 8px 10px; border-radius: var(--radius-sm); background: var(--color-state-error-soft); color: var(--color-state-error); font-size: var(--text-xs); }

.current-network {display:flex; gap:5px; align-items:center; min-width:0; font-size:var(--text-xs); color:var(--color-text-secondary);}
.current-network span {white-space:nowrap;overflow:hidden;text-overflow:ellipsis;}
.current-network svg {flex:none;color:var(--color-accent-hover);}
.close-btn {flex:none;margin-right:-5px;}
.conn-section {display:flex;flex-direction:column;gap:14px; margin-bottom:14px;}
.conn-section h3, .conn-section p {margin:0;}
.conn-section h3 {display:flex;align-items:center;gap:7px;color:var(--color-text-primary);font-size:var(--text-base);font-weight:600;}
.conn-section p {color:var(--color-text-secondary);font-size:var(--text-xs);line-height:1.55;}
.qr-card {
  display:grid;grid-template-columns:160px minmax(0,1fr);gap:21px;padding:14px 17px 14px 14px;align-items:center;
  border-radius:var(--radius-lg);isolation:isolate;position:relative;overflow:hidden;
  background:linear-gradient(120deg,var(--color-brand-primary-soft) 25%,var(--color-accent-soft));
}
.qr-card::before {content:"";position:absolute;inset:0;z-index:-1;
  background:radial-gradient(circle,#268dff38 .7px,transparent 1px) 0 0/10px 10px;
  mask-image:linear-gradient(154deg,#000,transparent 80%);}
.qr-code {width:160px;height:160px;display:grid;place-items:center;border-radius:10px;background:white;box-shadow:0 4px 15px #144c9512;}
.qr-svg {width:150px;height:150px;display:block;}
.qr-empty {font-size:var(--text-xs);color:#54617a;text-align:center;padding:8px;}
.qr-ways h3 {font-size:var(--text-md);margin:6px 0 5px;}
.qr-ways p {color:color-mix(in srgb,var(--color-text-primary) 30%,var(--color-text-secondary));max-width:12em;}
.pair-art,.pair-art span,.method-label,.join-url,.pin-row,.pin-value,.arrival,.arrival strong {display:flex;align-items:center;}
.pair-art {gap:2px;height:44px;margin-left:-3px;}
.pair-art .device-art:first-child {width:47px;}
.pair-art .device-art:last-child {width:37px;}
.pair-art span {gap:4px;color:var(--color-brand-primary);}
.pair-art i {width:4px;height:4px;border-radius:50%;background:currentColor;}
.pair-art i:nth-child(2) {animation-delay:.16s;}
.pair-art i:nth-child(3) {animation-delay:.32s;}
.method-label {justify-content:space-between;gap:5px;margin-bottom:5px;}
.method-label h3 svg {color:var(--color-text-brand);flex:none;}
.link-copy {padding:5px 8px;line-height:1.4;background:var(--color-brand-primary-soft);border-radius:6px;flex:none;}
.join-url {width:100%;gap:9px;justify-content:space-between;min-height:35px;margin:7px 0 10px;padding:7px 11px;cursor:pointer;
  background:var(--color-surface-page);color:var(--color-text-secondary);border:1px solid var(--color-border);border-radius:var(--radius-md);font-size:var(--text-xs);}
.join-url>span:first-child {white-space:nowrap;overflow:hidden;text-overflow:ellipsis;color:var(--color-text-primary);font:var(--text-sm) var(--font-mono);}
.join-url:hover {border-color:var(--color-border-strong);color:var(--color-text-brand);}
.join-url .copied {display:flex;align-items:center;gap:4px;flex:none;}
.pin-row {gap:7px;flex-wrap:wrap;}
.pin-info {flex:1;min-width:108px;line-height:1.4;}
.pin-info strong {font-size:var(--text-sm);font-weight:500;}
.pin-info small {display:block;color:var(--color-text-secondary);font-size:11px;margin-top:3px;}
.pin-value {gap:4px;font:600 20px var(--font-mono);color:var(--color-text-brand);font-variant-numeric:tabular-nums;}
.pin-value span {background:var(--color-brand-primary-soft);border-radius:6px;display:grid;place-items:center;width:25px;height:34px;}
.pin-value span:nth-child(4) {margin-left:5px;}
.pin-refresh {padding:6px;gap:5px;border-radius:6px;min-height:32px;font-size:var(--text-xs);color:var(--color-text-secondary);}
.pin-refresh:hover {background:var(--color-hover);color:var(--color-text-brand);}
.conn-more {border-top:1px solid var(--color-border);}
.conn-summary {display:flex;align-items:center;gap:9px;padding:11px 1px;min-height:42px;list-style:none;cursor:pointer;
  color:var(--color-text-primary);font-size:var(--text-sm);font-weight:500;user-select:none;}
.conn-summary::-webkit-details-marker {display:none;}
.conn-summary svg {color:var(--color-text-secondary);}
.conn-summary:hover,.conn-summary:hover svg {color:var(--color-text-brand);}
.conn-summary__chevron {margin-left:auto;transition:transform var(--transition-fast);}
.conn-more[open] .conn-summary__chevron {transform:rotate(180deg);}
.conn-more__body {display:flex;flex-direction:column;gap:10px;padding:0 1px 14px;}
.arrival {gap:8px;color:var(--color-text-primary);text-decoration:none;padding:7px 10px;background:var(--color-state-success-soft);border-radius:var(--radius-md);font-size:var(--text-sm);}
.arrival .device-art {width:34px;height:34px;}
.arrival span {flex:1;min-width:0;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;}
.arrival small {display:block;color:var(--color-text-secondary);}
.arrival strong {gap:4px;color:var(--color-text-brand);font-weight:500;}
@media(prefers-reduced-motion:no-preference) {
  .pair-art i {animation: travel 2.1s ease-in-out infinite;}
  .pin-value span {animation: roll .25s ease-out var(--delay) both;}
  .joined-enter-active,.conn-more[open]>.conn-more__body {animation: reveal .18s ease-out;}
  .joined-leave-active {display:none;}
  @keyframes travel {0%,60%,100%{transform:scale(.8);opacity:.38;}25%{transform:scale(1.35);opacity:1;}}
  @keyframes roll {from{transform:translateY(-3px);opacity:.2;}}
  @keyframes reveal {from{transform:translateY(-5px);opacity:0;}}
}
@media (max-height:650px) {
  .panel-inner {padding-block:10px 6px;}
  .panel-header {margin-bottom:8px;}
  .conn-section {gap:10px;margin-bottom:10px;}
  .qr-card {padding-block:9px;}
  .conn-summary {min-height:37px;padding-block:8px;}
}
@media (max-width:410px) {
  .qr-card {grid-template-columns:138px minmax(0,1fr);gap:12px;padding:10px;}
  .qr-code {width:138px;height:138px;}.qr-svg {width:130px;height:130px;}
  .pair-art {transform:scale(.78);transform-origin:left center;}
  .pin-info {flex-basis:100%;}
}
/* ── ② Copy rows & notes ── */
.copy-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
.copy-row__label { flex: 0 0 auto; color: var(--color-text-secondary); font-size: var(--text-xs); }
.copy-row__value-group { display: flex; min-width: 0; align-items: center; gap: 4px; }
.copy-row__value {
  overflow: hidden;
  color: var(--color-text-primary);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  text-align: right;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.note {
  margin: 0;
  color: var(--color-text-tertiary);
  font-size: var(--text-xs);
  line-height: 1.55;
}

/* ── ③ Settings rows ── */
.setting-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.setting-copy { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.setting-label { color: var(--color-text-primary); font-size: var(--text-sm); }
.setting-row small { color: var(--color-text-tertiary); font-size: var(--text-xs); line-height: 1.45; }
.setting-value {
  overflow: hidden;
  max-width: 160px;
  color: var(--color-text-secondary);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  text-align: right;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ── ④ Diagnostics footer ── */
.network-badge {
  align-self: flex-start;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 10px;
  border-radius: var(--radius-full);
  background: var(--color-brand-primary-soft);
  color: var(--color-text-brand);
  font-size: var(--text-xs);
  font-weight: var(--weight-medium);
}

.spin { animation: panel-spin 0.9s linear infinite; }
@keyframes panel-spin { to { transform: rotate(360deg); } }
</style>
