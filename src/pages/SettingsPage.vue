<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { ChevronRight, Check, Eye, EyeOff, Palette, CircleHelp } from "lucide-vue-next";
import DeviceArt from "@/components/common/DeviceArt.vue";
import { Sun, Moon, MonitorSmartphone, FolderOpen, ShieldCheck, FileText, Gauge, Info } from "lucide-vue-next";
import { useSettingsStore } from "@/stores/settings";
import { useAppStore } from "@/stores/app";
import { pickDirectory } from "@/services/tauri";
import type { ThemeMode } from "@/types";
import LanguageSelector from "@/components/settings/LanguageSelector.vue";
import AppSwitch from "@/components/ui/AppSwitch.vue";
import { useLocale, type Locale } from "@/i18n";
import type { CloseBehavior } from "@/services/tauri";
import { APP_NAME } from "@/config/brand";

const settingsStore = useSettingsStore();
const appStore = useAppStore();
const { locale, setLocale, t } = useLocale();

const route = useRoute();
const sections = [
  {id:"general",icon:Palette}, {id:"transfer",icon:FolderOpen},
  {id:"security",icon:ShieldCheck}, {id:"about",icon:Info}
] as const;
const section = computed(() => sections.find(item => item.id === route.query.section)?.id ?? "general");
const revealCode = ref(false);
watch(section, () => { revealCode.value = false; });
const selecting = ref(false);
const speedClamped = ref(false);
const maxFileSizeInput = computed(() => String(Math.round(settingsStore.maxFileSize / MAX_FILE_BYTES_PER_MB)));

const themeOptions = computed<{ value: ThemeMode; label: string; icon: typeof Sun }[]>(() => [
  { value: "light", label: t("theme.light"), icon: Sun },
  { value: "dark", label: t("theme.dark"), icon: Moon },
  { value: "system", label: t("theme.system"), icon: MonitorSmartphone },
]);

function selectTheme(mode: ThemeMode) {
  settingsStore.setThemeMode(mode);
}

function selectLocale(value: Locale) {
  setLocale(value);
}

function toggleApproval(value: boolean) {
  void settingsStore.setRequireApproval(value);
}

function setAuthorizationExpiryHours(hours: number) {
  settingsStore.setAuthorizationExpiryHours(hours);
}

function onSpeedLimitChange(event: Event) {
  const raw = Number((event.target as HTMLInputElement).value);
  const value = Number.isFinite(raw) ? raw : 0;
  const clamped = Math.max(0, Math.min(1024, Math.round(value)));
  speedClamped.value = clamped !== value || (event.target as HTMLInputElement).value === "";
  settingsStore.setDownloadSpeedLimitMbps(clamped);
  // Reflect the effective value back into the field.
  (event.target as HTMLInputElement).value = String(clamped);
}

/** audit-20: surface the previously hidden maxFileSize setting (MB, 0 = unlimited). */
const MAX_FILE_BYTES_PER_MB = 1024 * 1024;

function onMaxFileSizeChange(event: Event) {
  const input = event.target as HTMLInputElement;
  let mb = Math.round(Number(input.value));
  if (!Number.isFinite(mb) || mb < 0) mb = 0;
  if (mb > 102400) mb = 102400; // 100 GB sanity ceiling
  input.value = String(mb);
  settingsStore.setMaxFileSize(mb * MAX_FILE_BYTES_PER_MB);
}

const authorizationOptions = [
  { value: 0, labelKey: "settings.authorizationSession" },
  { value: 1, labelKey: "settings.authorizationHour" },
  { value: 24, labelKey: "settings.authorizationDay" },
  { value: 24 * 7, labelKey: "settings.authorizationWeek" },
] as const;

const closeOptions = computed<{ value: CloseBehavior; label: string }[]>(() => [
  { value: "minimize", label: t("settings.closeMinimize") },
  { value: "quit", label: t("settings.closeQuit") },
  { value: "ask", label: t("settings.closeAsk") },
]);

function toggleAutostart(value: boolean) {
  void settingsStore.setAutostart(value);
}

async function changeFolder() {
  if (selecting.value) return;
  selecting.value = true;
  try {
    const directory = await pickDirectory();
    if (directory) settingsStore.setReceiveFolder(directory);
  } catch {
    appStore.pushToast("error", t("prefs.folderError"));
  } finally {
    selecting.value = false;
  }
}
</script>

<template>
  <div class="ln-page">
    <header class="ln-top">
      <div><h1>{{t("settings.title")}}</h1><p>{{t("prefs.note")}}</p></div>
      <RouterLink class="ln-link" to="/help"><CircleHelp :size="16"/>{{t("help.title")}}</RouterLink>
    </header>
    <div class="prefs">
      <aside class="ln-panel">
        <div class="ln-figure local ln-row">
          <DeviceArt type="desktop"/>
          <span class="ln-grow">
            <strong class="ln-trunc">{{appStore.deviceName || t('prefs.deviceDefault')}}</strong>
            <span class="ln-sub ln-trunc">{{appStore.networkName || t(appStore.serverRunning ? 'app.running':'app.stopped')}}</span>
          </span>
        </div>
        <nav :aria-label="t('settings.title')">
          <button v-for="option in sections" :key="option.id" class="pick ln-row" type="button"
            @click="$router.replace({name:'settings',query:{section:option.id}})"
            :aria-current="option.id===section?'page':undefined" :class="{picked:option.id===section}">
            <component :is="option.icon" :size="17"/>{{ t('prefs.' + option.id) }}
          </button>
        </nav>
      </aside>
      <div class="ln-panel settings-card" :key="section">
        <template v-if="section==='general'">
          <section class="settings-section">
            <div class="section-header">
              <Sun :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("theme.title") }}</h2>
            </div>
            <div class="theme-options">
              <label
                v-for="opt in themeOptions"
                :key="opt.value"
                class="theme-option"
                :data-mode="opt.value"
                :class="{ 'theme-option--active': settingsStore.themeMode === opt.value }"
              >
                <input
                  type="radio"
                  name="theme"
                  :value="opt.value"
                  :checked="settingsStore.themeMode === opt.value"
                  class="theme-radio"
                  @change="selectTheme(opt.value)"
                />
                <span class="mini-screen" aria-hidden="true">
                  <i/><i/><i/><b/><b/><b/><b/><b/>
                </span>
                <span class="theme-option-label ln-row">
                  <component :is="opt.icon" :size="15" class="theme-option-icon" />{{opt.label}}
                  <Check :size="15" v-if="settingsStore.themeMode === opt.value"/>
                </span>
              </label>
            </div>
          </section>
          <hr class="settings-divider" />
          <LanguageSelector :model-value="locale" @update-model-value="selectLocale" />
          <hr class="settings-divider" />
          <section class="settings-section">
            <div class="section-header">
              <MonitorSmartphone :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.lifecycle") }}</h2>
            </div>
            <div class="toggle-row">
              <div class="toggle-info">
                <span class="toggle-label">{{ t("settings.autostart") }}</span>
                <span class="toggle-desc">{{ t("settings.autostartDescription") }}</span>
              </div>
              <AppSwitch
                :model-value="settingsStore.autostartEnabled"
                :aria-label="t('settings.autostart')"
                @update:model-value="toggleAutostart"
              />
            </div>
            <div class="close-behavior-row">
              <span class="toggle-label">{{ t("settings.closeBehavior") }}</span>
              <label v-for="option in closeOptions" :key="option.value" class="close-option">
                <input
                  type="radio"
                  name="close-behavior"
                  :value="option.value"
                  :checked="settingsStore.closeBehavior === option.value"
                  @change="settingsStore.setCloseBehavior(option.value)"
                />
                <span>{{ option.label }}</span>
              </label>
            </div>
          </section>
        </template>
        <template v-if="section==='transfer'">
          <section class="settings-section">
            <div class="section-header">
              <FolderOpen :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.receiveFolder") }}</h2>
            </div>
            <div class="folder-row">
              <code class="folder-path">{{ settingsStore.receiveFolder || t("prefs.emptyPath") }}</code>
              <button class="change-btn" :disabled="selecting" @click="changeFolder">{{ t("settings.change") }}</button>
            </div>
            <p class="ln-sub explains">{{t("prefs.newFiles")}}</p>
          </section>
          <hr class="settings-divider" />
          <section class="settings-section">
            <div class="section-header">
              <Gauge :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.transfer") }}</h2>
            </div>
            <div class="toggle-row">
              <div class="toggle-info">
                <span class="toggle-label">{{ t("settings.downloadSpeedLimit") }}</span>
                <span class="toggle-desc">{{ t("settings.downloadSpeedLimitDescription") }}</span>
              </div>
              <div class="speed-limit-picker">
                <input
                  type="number"
                  min="0"
                  :aria-label="t('settings.downloadSpeedLimit')"
                  max="1024"
                  step="1"
                  class="speed-limit-input"
                  :value="settingsStore.downloadSpeedLimitMbps"
                  @change="onSpeedLimitChange"
                />
                <!-- audit-9: label now matches the stored Mbps semantics -->
                <span class="speed-limit-unit">Mbps</span>
              </div>
            </div>
            <p v-if="speedClamped" class="clamp-hint">{{ t("settings.valueClamped") }}</p>
            <div class="toggle-row">
              <div class="toggle-info">
                <span class="toggle-label">{{ t("settings.maxFileSize") }}</span>
                <span class="toggle-desc">{{ t("settings.maxFileSizeDescription") }}</span>
              </div>
              <div class="speed-limit-picker">
                <input
                  type="number"
                  min="0"
                  step="1"
                  class="speed-limit-input"
                  max="102400"
                  :aria-label="t('settings.maxFileSize')"
                  :value="maxFileSizeInput"
                  @change="onMaxFileSizeChange"
                />
                <span class="speed-limit-unit">MB</span>
              </div>
            </div>
          </section>
        </template>
        <template v-if="section==='security'">
          <section class="settings-section">
            <div class="section-header">
              <ShieldCheck :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.security") }}</h2>
            </div>
            <div class="toggle-row">
              <div class="toggle-info">
                <span class="toggle-label">{{ t("settings.requireApproval") }}</span>
                <span class="toggle-desc">{{ t("settings.requireApprovalDescription") }}</span>
              </div>
              <AppSwitch
                :model-value="settingsStore.requireApproval"
                :aria-label="t('settings.requireApproval')"
                @update:model-value="toggleApproval"
              />
            </div>
            <div class="toggle-row">
              <div class="toggle-info">
                <span class="toggle-label">{{ t("settings.authorizationExpiry") }}</span>
                <span class="toggle-desc">{{ t("settings.authorizationExpiryDescription") }}</span>
              </div>
              <div class="expiry-picker">
                <button
                  v-for="option in authorizationOptions"
                  :key="String(option.value)"
                  class="expiry-chip"
                  :aria-pressed="settingsStore.authorizationExpiryHours === option.value"
                  :class="{ 'expiry-chip--active': settingsStore.authorizationExpiryHours === option.value }"
                  @click="setAuthorizationExpiryHours(option.value)"
                >
                  {{ t(option.labelKey) }}
                </button>
              </div>
            </div>
            <p class="ln-inset security-note" :class="{'is-off':!settingsStore.requireApproval}">
              {{t(settingsStore.requireApproval?'prefs.expiryNote':'prefs.safety')}}
            </p>
            <RouterLink class="ln-link" to="/devices">{{t("prefs.clients")}}<ChevronRight :size="15"/></RouterLink>
          </section>
        </template>
        <template v-if="section==='about'">
          <section class="settings-section">
            <div class="section-header">
              <Info :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.about") }}</h2>
            </div>
            <div class="about-grid">
              <div class="about-item">
                <span class="about-label">{{ t("settings.appName") }}</span>
                <span class="about-value">{{ APP_NAME }}</span>
              </div>
              <div class="about-item">
                <span class="about-label">{{ t("settings.version") }}</span>
                <span class="about-value">{{ appStore.appVersion }}</span>
              </div>
              <div class="about-item">
                <span class="about-label">{{ t("settings.deviceName") }}</span>
                <span class="about-value">{{ appStore.deviceName }}</span>
              </div>
              <div class="about-item">
                <span class="about-label">{{ t("settings.network") }}</span>
                <span class="about-value">{{ appStore.networkName }}</span>
              </div>
              <div class="about-item">
                <span class="about-label">{{ t("settings.localIp") }}</span>
                <span class="about-value">{{ appStore.localIp }}</span>
              </div>
              <div class="about-item">
                <span class="about-label">{{ t("settings.connectionCode") }}</span>
                <div class="ln-row">
                  <span class="about-value about-value--mono">{{ !appStore.connectionToken ? '—' : revealCode ? appStore.connectionToken : '••••••' }}</span>
                  <button v-if="appStore.connectionToken" type="button" class="ln-icon-btn"
                    :aria-label="t(revealCode?'prefs.mask':'prefs.reveal')" :aria-pressed="revealCode" @click="revealCode=!revealCode">
                    <component :is="revealCode?EyeOff:Eye" :size="16"/>
                  </button>
                </div>
              </div>
            </div>
            <RouterLink class="ln-link explains" to="/about">{{t("prefs.openAbout")}}<ChevronRight :size="15"/></RouterLink>
          </section>
          <hr class="settings-divider" />
          <section class="settings-section">
            <div class="section-header">
              <FileText :size="16" class="section-icon" />
              <h2 class="section-title">{{ t("settings.legal") }}</h2>
            </div>
            <p class="legal-description">
              {{ t("settings.legalDescription") }}
            </p>
            <nav class="legal-links" :aria-label="t('settings.legal')">
              <RouterLink to="/legal/terms">{{ t("settings.terms") }}</RouterLink>
              <RouterLink to="/legal/privacy">{{ t("settings.privacy") }}</RouterLink>
              <RouterLink to="/legal/disclaimer">{{ t("settings.disclaimer") }}</RouterLink>
            </nav>
          </section>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-section {
  padding: 4px 0;
}

.section-header {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 16px;
}

.section-icon {
  color: var(--color-brand-primary);
}

.section-title {
  font-size: var(--text-base);
  font-weight: var(--weight-semibold);
  color: var(--color-text-primary);
  margin: 0;
}

.settings-divider {
  border: none;
  border-top: 1px solid var(--color-border);
  margin: 20px 0;
}

.clamp-hint {
  margin: 6px 0 0;
  color: var(--color-state-warning);
  font-size: var(--text-xs);
}

/* Theme Options */
.theme-options {
  display: flex;
  gap: 12px;
}

.theme-option {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 9px;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: border-color var(--transition-fast), background var(--transition-fast);
  flex: 1;
}

.theme-option:hover {
  border-color: var(--color-border-strong);
  background: var(--color-hover);
}

.theme-option--active {
  border-color: var(--color-brand-primary);
  background: var(--color-selected);
}

.theme-radio {
  position: absolute;
  opacity: 0;
  pointer-events: none;
}

.theme-option-icon {
  color: var(--color-text-secondary);
}

.theme-option--active .theme-option-icon {
  color: var(--color-brand-primary);
}

.theme-option-label {
  font-size: var(--text-sm);
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
}

/* Folder Row */
.folder-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.folder-path {
  flex: 1;
  padding: 8px 12px;
  background: var(--color-surface-inset);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  font-size: var(--text-sm);
  font-family: var(--font-mono);
  color: var(--color-text-primary);
  overflow-wrap:anywhere; min-width:0;
}

.change-btn {
  padding: 8px 14px;
  border: 1px solid var(--color-border-strong);
  border-radius: var(--radius-md);
  background: var(--color-surface-card);
  color: var(--color-text-primary);
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
  cursor: pointer;
  transition: border-color var(--transition-fast), background var(--transition-fast);
  white-space: nowrap;
}

.change-btn:hover {
  background: var(--color-hover);
  border-color: var(--color-brand-primary);
  color: var(--color-text-brand);
}

/* Toggle */
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

.toggle-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.toggle-label {
  font-size: var(--text-base);
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
}

.toggle-desc {
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
}

.expiry-picker {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 8px;
  max-width: 100%;
}

.expiry-chip {
  padding: 8px 12px;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: transparent;
  color: var(--color-text-secondary);
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
  cursor: pointer;
  transition: border-color var(--transition-fast), background var(--transition-fast);
}

.expiry-chip:hover {
  border-color: var(--color-brand-primary);
  color: var(--color-text-brand);
}

.expiry-chip--active {
  border-color: var(--color-brand-primary);
  background: var(--color-brand-primary-soft);
  color: var(--color-text-brand);
}

.speed-limit-picker {
  display: flex;
  align-items: center;
  gap: 6px;
  flex: 0 0 auto;
}

.speed-limit-input {
  width: 84px;
  min-height: 36px;
  padding: 0 10px;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  background: var(--color-surface-page);
  color: var(--color-text-primary);
  font: inherit;
  text-align: right;
}

.speed-limit-input:focus {
  outline: none;
  border-color: var(--color-brand-primary);
}

.speed-limit-unit {
  color: var(--color-text-tertiary);
  font-size: var(--text-xs);
  white-space: nowrap;
}

.close-behavior-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px 18px;
  margin-top: 18px;
}

.close-option {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--color-text-secondary);
  font-size: var(--text-sm);
  cursor: pointer;
}

.legal-description {
  margin: 0;
  color: var(--color-text-secondary);
  font-size: var(--text-sm);
  line-height: 1.7;
}

.legal-links {
  display: flex;
  flex-wrap: wrap;
  gap: 14px;
  margin-top: 12px;
}

.legal-links a {
  color: var(--color-brand-primary);
  font-size: var(--text-sm);
  text-decoration: none;
}

.legal-links a:hover {
  text-decoration: underline;
}

/* About Grid */
.about-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.about-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.about-label {
  font-size: var(--text-xs);
  color: var(--color-text-tertiary);
}

.about-value {
  font-size: var(--text-sm);
  color: var(--color-text-primary);
  font-weight: var(--weight-medium);
}

.about-value--mono {
  font-family: var(--font-mono);
}

.prefs {display:grid;grid-template-columns:clamp(236px,25%,310px) minmax(0,1fr);gap:18px;align-items:start;}
.local {padding:19px;gap:12px;border-radius:var(--radius-lg) var(--radius-lg) 0 0;border-bottom:1px solid var(--color-border);}
.local strong {margin-bottom:5px;font-size:var(--text-base);font-weight:var(--weight-semibold);}
.local .device-art {width:51px;height:51px;}
aside nav {padding:10px;display:grid;gap:2px;}
.pick {color:var(--color-text-secondary);background:none;border:0;cursor:pointer;text-align:left;gap:12px;min-height:46px;padding:10px 14px;border-radius:var(--radius-md);font-size:var(--text-base);}
.pick svg {flex:none;}
.pick:hover {background:var(--color-hover);}
.pick.picked {background:var(--color-selected);color:var(--color-text-brand);font-weight:var(--weight-semibold);}
.settings-card {padding:22px 27px;}
.settings-card .section-title {font-size:var(--text-md);}
.settings-card :deep(.language-section) {display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;}
.settings-card :deep(.language-section .section-header) {margin:0;}
.settings-card :deep(.language-section .section-title) {font-size:var(--text-md);}
.settings-card :deep(.language-option:focus-within),.theme-option:focus-within {outline:3px solid var(--color-ring);outline-offset:2px;}
.theme-option {min-width:0;}
.theme-option-label {justify-content:center;gap:6px;line-height:22px;min-height:24px;flex-wrap:wrap;}
.theme-option--active .theme-option-label {color:var(--color-text-brand);}
.mini-screen {width:100%;height:83px;background:#eef3fc;box-shadow:inset 0 0 0 1px #61769421;display:block;position:relative;overflow:hidden;border-radius:8px;}
.mini-screen:before {content:"";background:#fff;position:absolute;inset:1px 1px auto;height:17px;border-radius:8px 8px 0 0;}
.mini-screen i {position:absolute;width:4px;height:4px;top:7px;left:9px;border-radius:4px;background:#8ca1bf;opacity:.6;}
.mini-screen i:nth-child(2) {left:16px;}.mini-screen i:nth-child(3) {left:23px;}
.mini-screen b {position:absolute;left:6%;top:32%;height:55%;width:56%;border-radius:5px;background:#fff;}
.mini-screen b:nth-of-type(2) {left:auto;right:6%;width:27%;}
.mini-screen b:nth-of-type(3) {left:13%;top:44%;height:5px;width:24%;background:#2d72ff;}
.mini-screen b:nth-of-type(4) {left:13%;top:60%;height:4px;width:38%;background:#97b8ed;}
.mini-screen b:nth-of-type(5) {left:13%;top:70%;height:4px;width:29%;background:#bdd3f5;}
[data-mode=dark] .mini-screen {background:#18202e;}
[data-mode=dark] .mini-screen:before,[data-mode=dark] .mini-screen b:nth-of-type(-n + 2) {background:#29384d;}
[data-mode=system] .mini-screen {background:linear-gradient(115deg,#eef3fc 50%,#18202e 50%);}
[data-mode=system] .mini-screen:before {background:linear-gradient(115deg,white calc(50% + 15px),#29384d calc(50% + 15px));}
[data-mode=system] .mini-screen b:nth-of-type(1) {background:linear-gradient(115deg,white calc(78% - 3px),#29384d calc(78% - 3px));}
[data-mode=system] .mini-screen b:nth-of-type(2) {background:#29384d;}
.toggle-row {padding:6px 0;line-height:1.65;}
.toggle-row+.toggle-row {margin-top:14px;}
.toggle-row:has(.expiry-picker) {display:grid;justify-content:stretch;gap:11px;margin-top:20px;}
.expiry-picker {justify-content:flex-start;}
.close-option input {accent-color:var(--color-brand-primary);}
.security-note {margin:18px 0;padding:15px;line-height:1.7;color:var(--color-text-secondary);}
.security-note.is-off {color:var(--ln-wait);background:var(--color-state-warning-soft);}
.explains {margin-top:12px;}
.about-item {min-width:0;gap:6px;}.about-value {overflow-wrap:anywhere;}
.speed-limit-input {width:108px;font-family:var(--font-mono);font-size:var(--text-base);}
.speed-limit-unit {width:38px;}
.settings-card .ln-link {width:fit-content;}
@container workspace (max-width:860px) {
 .settings-card {padding:18px;}
 .theme-options {gap:7px;}.mini-screen {height:65px;}
 .theme-option {padding:6px;}
}
@container workspace (max-width:735px) {
 .prefs {grid-template-columns:minmax(0,1fr);gap:12px;}
 .local {display:none;}aside nav {display:flex;overflow:auto;}.pick {white-space:nowrap;min-height:38px;}
}
@media (prefers-reduced-motion:no-preference){
 .settings-card {animation:panel-in .27s ease-out;}
 .theme-option .mini-screen b {transition:transform var(--transition-spring);}
 .theme-option:hover .mini-screen b:nth-of-type(2) {transform:translateY(-3px);}
 .theme-option:hover .mini-screen b:nth-of-type(3) {transform:scaleX(1.2);transform-origin:left;}
}
@keyframes panel-in {from {opacity:.3;transform:translateX(5px);}to {opacity:1;transform:none;}}
</style>
