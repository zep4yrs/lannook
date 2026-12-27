<script setup lang="ts">
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Home, Unplug } from "lucide-vue-next";
import { useLocale } from "@/i18n";
import { isTauri } from "@/services/tauri";
import AppButton from "@/components/ui/AppButton.vue";
import DeviceArt from "@/components/common/DeviceArt.vue";
const router = useRouter();
const route = useRoute();
const { t } = useLocale();
const hasBack = !!window.history.state?.back;
function goHome() {
  if (isTauri()) void router.replace({name:'home'});
  else void router.replace({name:'mobile-send',query:route.query.token?{token:route.query.token}:{}});
}
</script>
<template>
  <main class="ln-page missing">
    <article class="ln-panel">
      <div class="ln-figure connection">
        <DeviceArt type="desktop"/><i/><Unplug :size="25"/><i/><DeviceArt type="browser" offline/>
      </div>
      <div class="message">
        <h1><span>404</span>{{t("notFound.title")}}</h1><p>{{t("info.notfound")}}</p>
        <nav class="ln-row">
          <AppButton v-if="hasBack" variant="secondary" @click="router.back()"><ArrowLeft :size="15"/>{{t("common.back")}}</AppButton>
          <AppButton @click="goHome"><Home :size="16"/>{{t("notFound.back")}}</AppButton>
        </nav>
      </div>
    </article>
  </main>
</template>
<style scoped>
.missing {display:grid;place-items:center;min-height:100vh;padding:20px;}
article {width:min(100%,480px);overflow:hidden;}
.connection {display:flex;align-items:center;justify-content:center;gap:12px;padding:32px 10px;color:var(--color-text-brand);}
.connection i {width:10%;border-top:2px dashed var(--color-border-focus);}
.connection .device-art {width:72px;height:72px;}
.message {padding:27px 32px 32px;text-align:center;}
h1 {font-size:var(--text-xl);}
h1 span {color:var(--color-text-brand);margin-right:12px;font-family:var(--font-mono);}
p {line-height:1.7;margin:11px auto 22px;max-width:36ch;color:var(--color-text-secondary);}
nav {justify-content:center;flex-wrap:wrap;}
</style>
