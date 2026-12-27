import type { TransferTask } from "@/types";
import { displayStatus, isActiveTask } from "./transferState";

export function asTimestamp(raw: string | number | undefined) {
  if (!raw) return 0;
  if (/^\d+$/.test(String(raw))) {
    const n = Number(raw);
    return n < 1e11 ? n*1000 : n;
  }
  const result = Date.parse(String(raw));
  return Number.isFinite(result) ? result : 0;
}

export function normalizeTransfer(row: TransferTask): TransferTask {
  const total = Math.max(0, Number(row.totalBytes) || 0);
  const status = displayStatus(row);
  const bytes = status === "completed" ? total : Math.min(total, Math.max(0,Number(row.transferredBytes) || 0));
  return {
    ...row, status, totalBytes:total, transferredBytes:bytes,
    progress:status === "completed" ? 1 : total ? bytes / total : 0,
    files:Array.isArray(row.files) ? row.files : [],
    speedBytesPerSecond:status === "transferring" ? Math.max(0,Number(row.speedBytesPerSecond)||0) : 0,
  };
}

// Only compare counters during the same leg. A relay has two independent legs.
export function mergeBrowserTransfer(snapshot: TransferTask, live?: TransferTask, changedDuringFetch = false) {
  const row = normalizeTransfer(snapshot);
  if (!live) return row;
  if (changedDuringFetch && !isActiveTask(live)) return live;
  if (!isActiveTask(row)) return row;
  if (live.status === "completed" || live.status === "cancelled" || live.status === "rejected" || live.status === "expired") {
    return live;
  }
  if (row.relayStage !== live.relayStage || live.status === "failed") return row;
  const status = changedDuringFetch ? live.status : row.status;
  const bytes = Math.min(row.totalBytes,Math.max(row.transferredBytes, live.transferredBytes));
  const rate = changedDuringFetch ? live.speedBytesPerSecond : row.speedBytesPerSecond;
  return {
    ...row, status, transferredBytes:bytes, progress:row.totalBytes ? bytes / row.totalBytes : 0,
    speedBytesPerSecond:status==="transferring" ? rate : 0,
    remainingSeconds:status==="transferring" && rate>0 ? Math.ceil((row.totalBytes-bytes)/rate) : undefined,
  };
}
