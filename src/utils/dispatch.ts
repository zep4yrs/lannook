import type { TransferTask, Device } from "@/types";

export const deliverable = (device?: Device) => Boolean(device?.approved && device.online);
export const dispatchRetryable = (task: TransferTask) => !!task.dispatchId &&
  ["cancelled", "expired", "failed"].includes(task.status);

export function activeMembers(tasks: TransferTask[], id: string) {
  const members = new Map<string, TransferTask>();
  for (const task of tasks) {
    if (!id || task.dispatchId !== id || task.direction !== "download_from_host") continue;
    const former = members.get(task.targetDeviceId);
    if (!former || (task.dispatchAttempt ?? 0) > (former.dispatchAttempt ?? 0)) {
      members.set(task.targetDeviceId, task);
    }
  }
  return [...members.values()].sort((a,b) => a.targetDeviceId.localeCompare(b.targetDeviceId));
}

export function dispatchStats(tasks: TransferTask[]) {
  let done = 0, sent = 0, total = 0;
  for (const task of tasks) {
    if (task.status === "completed") done++;
    total += task.totalBytes;
    sent += task.status === "completed" ? task.totalBytes :
      Math.max(0, Math.min(task.totalBytes, task.transferredBytes));
  }
  const progress = total ? sent / total : tasks.length ? done / tasks.length : 0;
  return { done, sent, total, progress };
}

export type DownloadSample = {
  transferId: string;
  fileId: string;
  transferredBytes: number;
  speedBytesPerSecond: number;
};

// Download telemetry is emitted per file. Concurrent downloads, retries and
// duplicate frames must never cause a whole dispatch to jump to 100%.
export class DownloadMeter {
  private samples = new Map<string, Map<string, { bytes: number; rate: number; at: number }>>();

  update(task: TransferTask, event: DownloadSample, now = Date.now()): Partial<TransferTask> | null {
    if (event.transferId !== task.id || !Number.isFinite(event.transferredBytes) ||
        ["completed","cancelled","failed","rejected","expired","paused"].includes(task.status)) return null;
    const file = task.files.find(row => row.id === event.fileId);
    if (!file) return null;
    let group = this.samples.get(task.id);
    if (!group) { group = new Map(); this.samples.set(task.id, group); }
    const bytes = Math.max(group.get(file.id)?.bytes ?? 0, Math.min(file.size, event.transferredBytes));
    const rate = bytes === file.size ? 0 : Math.max(0, Number(event.speedBytesPerSecond) || 0);
    group.set(file.id, { bytes, rate, at: now });
    let sent = 0, speed = 0;
    for (const sample of group.values()) {
      sent += sample.bytes;
      if (now - sample.at <= 1800) speed += sample.rate;
    }
    const transferredBytes = Math.min(task.totalBytes, Math.max(task.transferredBytes, sent));
    return {
      status: "transferring", transferredBytes, speedBytesPerSecond: speed,
      progress: task.totalBytes > 0 ? transferredBytes / task.totalBytes : 0,
      remainingSeconds: speed > 0 ? Math.ceil((task.totalBytes - transferredBytes) / speed) : undefined,
    };
  }

  retain(rows: TransferTask[]) {
    const keep = new Set(rows.filter(row => ["accepted","transferring","paused"].includes(row.status)).map(row => row.id));
    for (const id of this.samples.keys()) if (!keep.has(id)) this.samples.delete(id);
  }
}
