<script setup lang="ts">
import { computed, useId } from 'vue';
const id = 'dev' + useId().replace(/[^a-z0-9]/gi, '');
import { displayType } from "@/utils/deviceProfile";
const props = defineProps<{ type?: string; platform?: string; offline?: boolean }>();
const shape = computed(() => displayType(props.type, props.platform));
</script>
<template>
  <svg class="device-art" :data-device-type="shape" :class="{ 'is-offline':offline, 'apple': /ios|ipad|mac/i.test(platform || '') }"
    viewBox="0 0 52 52" aria-hidden="true" focusable="false">
    <defs>
      <linearGradient :id="id" x1="0" y1=".12" x2=".78" y2="1">
        <stop stop-color="var(--light)"/><stop offset=".6" stop-color="var(--mid)"/><stop offset="1" stop-color="var(--deep)"/>
      </linearGradient>
    </defs>
    <ellipse cx="26" cy="47" rx="17" ry="2" fill="var(--mid)" opacity=".12"/>
    <g v-if="shape==='phone' || shape==='tablet'" :transform="shape==='tablet'?'translate(-9.1 2.7) scale(1.35 .9)':undefined">
      <rect x="13" y="3" width="26" height="44" rx="6.4" fill="#182e53" />
      <rect x="14.5" y="4.6" width="23" height="40.6" rx="5" :fill="`url(#${id})`" />
      <path d="M15 34Q21 26 26 23t11-13v17Q30 28 25 33t-10 7Z" fill="white" opacity=".26"/>
      <path d="M15 38Q23 25 37 24v16q0 5-5 5H20q-5 0-5-5Z" fill="var(--light)" opacity=".29"/>
      <rect v-if="shape==='phone'" x="22" y="6" width="8" height="2.5" rx="1.25" fill="#182e53" />
      <path d="M22 42.5h8" stroke="white" stroke-width="1.5" stroke-linecap="round"/>
    </g>
    <g v-else-if="shape==='browser'">
      <rect x="5" y="8" width="42" height="34" rx="5" fill="#1a335d"/>
      <rect x="7" y="15" width="38" height="25" rx="2.5" :fill="`url(#${id})`" />
      <circle v-for="x in [10,14,18]" :key="x" :cx="x" cy="11.5" r="1" fill="white"/>
      <g stroke="#fff" stroke-width="1.45" fill="none" opacity=".93">
        <circle cx="26" cy="27.5" r="8.5"/><ellipse cx="26" cy="27.5" rx="3.6" ry="8.5"/>
        <path d="M17.5 27.5h17M19 23.5q7 3 14 0M19 31.5q7-3 14 0"/>
      </g>
    </g>
    <g v-else>
      <path v-if="shape!=='laptop'" d="M21 34h10l1 7h4a2 2 0 0 1 2 2H14a2 2 0 0 1 2-2h4Z" fill="#8ca3be"/>
      <rect x="4" y="8" width="44" height="29" rx="4.6" fill="#1a335d"/>
      <rect x="6" y="10" width="40" height="24.6" rx="2.7" :fill="`url(#${id})`"/>
      <path d="M6 30c12-14 21-4 40-16v7C29 30 19 23 6 33Z" fill="#fff" opacity=".35"/>
      <path v-if="shape==='laptop'" d="M1 36h50q0 5-6 5H7q-6 0-6-5Z" fill="#93abc5"/>
    </g>
  </svg>
</template>
<style scoped>
.device-art { --light:#86f1ef; --mid:#14b8ce; --deep:#1271c9; width:46px; height:46px;flex:none;overflow:visible; }
.apple { --light:#b5e5ff; --mid:#548cff; --deep:#353fc4; }
.is-offline { filter:grayscale(.95); opacity:.62; }
</style>