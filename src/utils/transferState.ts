import type { TransferTask, TransferStatus } from "@/types";

type Stage = Pick<TransferTask,"direction"|"status"|"acceptedAt"|"relayStage">;

// On disk the invitation state is "pending". The live events also use
// "awaiting_acceptance". The user should see the same state after a restart.
export function displayStatus(task: Stage): TransferStatus {
  if (task.status !== "pending") return task.status;
  if (task.acceptedAt) return "accepted";
  if (task.direction === "download_from_host" || task.relayStage === "waiting_for_target")
    return "awaiting_acceptance";
  return "waiting";
}

export function isOutgoingInvitation(task: Stage) {
  return task.direction === "download_from_host" && !task.acceptedAt &&
    ["requesting","waiting","awaiting_acceptance"].includes(displayStatus(task));
}

export function isActiveTask(task: Stage) {
  return ["transferring","verifying","waiting","requesting","awaiting_acceptance","accepted","paused"]
    .includes(displayStatus(task));
}

export function retryableTask(task: Stage) {
  // Cancel discards the staging directory. No bytes can be recovered by a
  // resume command. A new invitation requires an explicit file selection.
  return task.status === "failed";
}

export function requiresAttention(task: Stage) {
  return ["paused","failed","awaiting_acceptance","rejected","expired"].includes(displayStatus(task));
}
