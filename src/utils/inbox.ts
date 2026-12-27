import type { TransferTask } from '@/types';

export function fileGroup(name: string) {
  const ext = name.split('.').pop()?.toLowerCase() || '';
  if (/^(png|jpg|jpeg|gif|avif|heif|heic|webp|svg|mp4|mov|avi|mkv|webm|mp3|flac|wav|m4a)$/.test(ext)) return 'media';
  if (/^(pdf|docx?|xlsx?|pptx?|txt|md|csv|odt|ods|epub)$/.test(ext)) return 'docs';
  if (/^(zip|rar|7z|tar|tgz|gz|bz2|xz|zst)$/.test(ext)) return 'archives';
  return 'others';
}

export function inboxFiles(history: TransferTask[]) {
  return history.filter(task=>task.direction==="upload_to_host" && task.status==="completed")
    .sort((a,b)=>Date.parse(b.completedAt ?? b.createdAt)-Date.parse(a.completedAt ?? a.createdAt))
    .flatMap(task=>task.files.map(file=>{
      const savedPath = file.savedPath || (task.files.length===1 ? task.savePath : undefined);
      // A name may have changed to avoid overwriting a file on the host.
      // Only the per-file receipt proves the actual final name and location.
      const name = file.savedPath?.split(/[\\/]/).pop() || file.name;
      return {
        id:file.id, taskId:task.id, size:file.size, name, original:file.name,
        date:task.completedAt ?? task.createdAt, sourceId:task.sourceDeviceId, savedPath,
        group:fileGroup(name), siblings:task.files.length,
      };
    }));
}

export type InboxItem = ReturnType<typeof inboxFiles>[number];
