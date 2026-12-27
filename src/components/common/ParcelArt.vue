<script setup lang="ts">
import { useId } from 'vue';
const id = useId().replace(/[^a-z0-9]/gi, '');
const fill = (key: string) => `url(#${id}${key})`;
defineProps<{ active?: boolean; sent?: boolean }>();
</script>

<template>
  <svg class="parcel" :class="{ 'is-active': active, 'is-sent': sent }"
    viewBox="0 0 360 184" fill="none" focusable="false" aria-hidden="true">
    <defs>
      <linearGradient :id="id+'rear'" x1=".2" x2=".9" y2="1">
        <stop stop-color="#418dff"/><stop offset=".72" stop-color="#1654e2"/><stop offset="1" stop-color="#1145bc"/>
      </linearGradient>
      <linearGradient :id="id+'face'" x1="0" x2=".35" y1="0" y2="1">
        <stop stop-color="#7cdcff"/><stop offset=".42" stop-color="#419eff"/><stop offset="1" stop-color="#2269f8"/>
      </linearGradient>
      <linearGradient :id="id+'paper'" x2=".22" y2="1">
        <stop stop-color="white"/><stop offset=".75" stop-color="#d8ecff"/><stop offset="1" stop-color="#94c5ff"/>
      </linearGradient>
      <linearGradient :id="id+'photo'" x1=".8" x2=".24" y2="1">
        <stop stop-color="#96f6f2"/><stop offset="1" stop-color="#09bacd"/>
      </linearGradient>
      <linearGradient :id="id+'lip'" x2=".12" y2="1">
        <stop stop-color="white" stop-opacity=".94"/><stop offset="1" stop-color="#7fcaff" stop-opacity=".34"/>
      </linearGradient>
      <radialGradient :id="id+'pool'">
        <stop stop-color="#006fff" stop-opacity=".22"/><stop offset="1" stop-color="#006fff" stop-opacity="0"/>
      </radialGradient>
    </defs>
    <ellipse cx="185" cy="159" rx="115" ry="16" :fill="fill('pool')" />
    <g class="trail" stroke-linecap="round" stroke-width="1.6">
      <path d="M18 111c18 27 54 23 83-1M257 82c40-36 69-29 78-10 6 13-9 28-26 14-14-12 6-41 25-52" stroke="#82c1fa" stroke-dasharray="3 7"/>
      <path d="M74 46v11m-5.5-5.5h11M285 119v13m-6.5-6.5h13" stroke="#398aff" stroke-width="2.2"/>
      <circle cx="49" cy="93" r="3.25" stroke="#16bdd0" stroke-width="2.1"/>
      <circle cx="267" cy="27" r="2.7" fill="#629fff"/>
    </g>
    <g class="tray">
      <path d="M106 69a11 11 0 0 1 10-13l37-5q6-1 10 4l9 9 66-7q12-1 13 11l3 71q1 10-10 12l-115 11q-11 1-12-10Z" :fill="fill('rear')"/>
      <g class="sheets">
        <g transform="rotate(-17 163 78)">
          <rect x="132" y="26" width="69" height="98" rx="8" fill="#79aeed"/>
          <rect x="131" y="23" width="68" height="98" rx="8" :fill="fill('paper')" stroke="#cee1ff"/>
          <path d="M144 42h20M144 54h39m-39 10h32m-32 10h18" stroke="#83b4ff" stroke-width="4.5" stroke-linecap="round"/>
        </g>
        <g transform="rotate(9 208 74)">
          <rect x="173" y="17" width="74" height="94" rx="10" fill="#70a8eb"/>
          <rect x="172" y="14" width="74" height="94" rx="10" :fill="fill('paper')" stroke="#c1dfff"/>
          <rect x="180" y="22" width="58" height="53" rx="5.5" :fill="fill('photo')"/>
          <circle cx="222" cy="35" r="6" fill="white" opacity=".92"/>
          <path d="m180 58 13-14q4-4 8 0l21 25h-42Z" fill="#15a3cc"/>
          <path d="m180 66 11-10q4-3 7 0l7 6 14-14q3-3 6 0l13 11v10q0 6-6 6h-46q-6 0-6-6Z" fill="#1479e9"/>
        </g>
      </g>
      <g class="front">
        <path d="M118 104q0-11 11-12l120-14q12-1 11 11l-6 50q-1 10-13 12l-111 12q-10 1-11-10Z" fill="#1760db"/>
        <path d="M119 101q0-10 10-11l119-14q12-1 11 11l-6 49q-1 10-12 11l-111 13q-9 1-10-9Z" :fill="fill('face')" fill-opacity=".94" :stroke="fill('lip')" stroke-width="2"/>
        <path d="m129 93 117-14" stroke="#b8f4ff" stroke-width="1.7" stroke-linecap="round"/>
        <path v-if="sent" d="m177 121 8 8 16-20" stroke="white" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>
        <g v-else transform="rotate(-6 187 120)" stroke="white" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round">
          <path d="M188 131v-25m-10 10 10-10 10 10"/>
        </g>
      </g>
    </g>
  </svg>
</template>

<style scoped>
.parcel { display:block; width:clamp(220px,65%,330px); max-width:100%; height:auto; overflow:visible; }
.sheets,.front,.tray,.trail { transform-box:fill-box; transform-origin:50% 100%; }
@media (prefers-reduced-motion:no-preference) {
  .sheets,.front,.trail { transition:transform .48s cubic-bezier(.22,.82,.22,1); }
  .tray { animation:parcel-land .62s cubic-bezier(.22,.75,.22,1) both; }
  .trail { animation:parcel-fade .6s .12s both; }
  .is-active .sheets { transform:translateY(-11px) rotate(-4deg); }
  .is-active .front { transform:translateX(4px) scaleY(.91); }
  .is-active .trail { transform:scale(1.075); }
  .is-sent .sheets { transform:translateY(7px); }
}
@keyframes parcel-land {
  0% { transform:translateY(12px) scale(.88); opacity:0; }
  62% { transform:translateY(-3px) scale(1.02); opacity:1; }
  100% { transform:none; opacity:1; }
}
@keyframes parcel-fade { from { opacity:0; } to { opacity:1; } }
</style>
