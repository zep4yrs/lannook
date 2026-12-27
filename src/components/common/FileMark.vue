<script setup lang="ts">
import { computed } from "vue";
import { FileArchive, FileSpreadsheet, Image, Film, FileText, Music, File } from "lucide-vue-next";
const props=defineProps<{ name:string }>();
const mark=computed(()=>{
  const ext=props.name.split('.').pop()?.toLowerCase();
  if(!ext) return [File,'plain'] as const;
  if(/^(png|jpe?g|gif|svg|webp|avif|heic|fig)$/.test(ext)) return [Image,'picture'] as const;
  if(/^(zip|rar|7z|tar|gz|zst)$/.test(ext)) return [FileArchive,'archive'] as const;
  if(/^(xlsx?|csv|ods)$/.test(ext)) return [FileSpreadsheet,'sheet'] as const;
  if(/^(mp4|mov|webm|avi|mkv)$/.test(ext)) return [Film,'media'] as const;
  if(/^(mp3|wav|flac|aac)$/.test(ext)) return [Music,'media'] as const;
  if(/^(pdf|pptx?)$/.test(ext)) return [FileText,'pdf'] as const;
  return [FileText,'plain'] as const;
});
</script>
<template>
  <span class="file-mark" :class="mark[1]" aria-hidden="true">
    <component :is="mark[0]" :size="18" :stroke-width="1.85" />
  </span>
</template>
<style scoped>
.file-mark { --tone:var(--color-brand-primary); display:inline-grid; place-items:center; flex:none;
  height:34px; width:34px; background:color-mix(in srgb,var(--tone) 11%,transparent);
  border-radius:var(--radius-md); color:color-mix(in srgb,var(--tone) 86%,var(--color-text-primary)); }
.archive {--tone:#db8c13}.sheet {--tone:var(--color-state-success)}.pdf {--tone:#ed5b45}
.picture {--tone:var(--color-accent)}.media {--tone:#9061eb}
</style>