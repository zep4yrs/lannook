import type { TransferTask, TransferStatus } from "@/types";

export type ActivityPhase = "waiting" | "running" | "paused" | "completed" | "incomplete" | "cancelled" | "rejected";
export interface Activity {
  key: string;
  task: string;
  dispatchId?: string;
  phase: ActivityPhase;
  count: number;
  done: number;
  total: number;
  filename?: string;
}
const finalStatuses = new Set<TransferStatus>(["completed","failed","expired","rejected","cancelled"]);
const streaming = new Set<TransferStatus>(["accepted","transferring","verifying"]);

function phase(tasks: TransferTask[]): ActivityPhase {
  if (tasks.every(t => t.status === "completed")) return "completed";
  if (tasks.every(t => t.status === "cancelled")) return "cancelled";
  if (tasks.every(t => t.status === "rejected")) return "rejected";
  if (tasks.every(t => finalStatuses.has(t.status))) return "incomplete";
  if (tasks.some(t => streaming.has(t.status))) return "running";
  if (tasks.some(t => t.status === "paused")) return "paused";
  return "waiting";
}

/** Project only the lifecycle fields. Byte and speed updates do not invalidate this view. */
export function transferActivities(rows: TransferTask[]): Map<string, Activity> {
  const groups = new Map<string, Map<string, TransferTask>>();
  for (const row of rows) {
    const key = row.dispatchId ? "dispatch:" + row.dispatchId : "task:" + row.id;
    const members = groups.get(key) ?? new Map<string, TransferTask>();
    const previous = members.get(row.targetDeviceId);
    if (!previous || (previous.dispatchAttempt ?? 0) < (row.dispatchAttempt ?? 0)) {
      members.set(row.targetDeviceId, row);
    }
    groups.set(key,members);
  }
  const activities = new Map<string, Activity>();
  for (const [key, members] of groups) {
    const tasks = [...members.values()];
    const current = tasks.find(t => !finalStatuses.has(t.status)) ??
      tasks.find(t => t.status !== "completed") ?? tasks[0];
    const files = current.files ?? [];
    activities.set(key, {
      key, task:current.id, dispatchId:current.dispatchId || undefined,
      phase:phase(tasks), count:files.length, done:tasks.filter(t => t.status==="completed").length,
      total:tasks.length, filename:files.length === 1 ? files[0].name : undefined,
    });
  }
  return activities;
}

export function changedActivities(previous: Map<string, Activity> | undefined, next: Map<string, Activity>) {
  if (!previous) return [];
  return [...next.values()].filter(item => {
    const former = previous.get(item.key);
    if (!former) return true;
    if (former.phase === item.phase) return false;
    // The recipient can leave the first file in a batch open while the others wait.
    // Never go back to "request sent" in the middle of the same distribution.
    if (item.phase === "waiting" && item.dispatchId && item.total === former.total &&
        (former.phase === "running" || item.done > former.done)) return false;
    return true;
  });
}
