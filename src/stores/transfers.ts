import { DownloadMeter, type DownloadSample } from "@/utils/dispatch";
import { defineStore } from "pinia";
import { ref, computed } from "vue";
import type { TransferTask } from "../types";
import {
  isTauri,
  getTransfers,
  cancelTransfer as tauriCancelTransfer,
  sendFilesToDevice,
  pauseTransferCmd,
  resumeTransferCmd,
  deleteTransfers as tauriDeleteTransfers,
} from "@/services/tauri";
import type { SendTransferResult } from "@/services/tauri";
import { wsClient } from "@/services/websocket";
import { genId } from "@/utils/format";
import { displayStatus, isActiveTask, retryableTask } from "@/utils/transferState";
import { useLocale } from "@/i18n";
import { useAppStore } from "@/stores/app";

// A file queued for sending (from drag & drop or the file picker)
export interface PendingTransferFile {
  id: string;
  name: string;
  size: number;
  path?: string;
}

export const useTransfersStore = defineStore("transfers", () => {
  const { t } = useLocale();
  const appStore = useAppStore();
  const transfers = ref<TransferTask[]>([]);
  const meter = new DownloadMeter();
  // True until the first snapshot lands, so lists can render placeholders
  // instead of asserting "no data" before the fetch resolves.
  const hasLoaded = ref(false);
  const isLoading = computed(() => !hasLoaded.value);

  // Files queued by the user (drag & drop / picker) waiting to be sent
  const pendingFiles = ref<PendingTransferFile[]>([]);

  // Track if WebSocket listeners have been registered to prevent duplicates
  const listenersRegistered = ref(false);
  let latestFetchRequest = 0;
  let liveUpdateSequence = 0;
  let refreshTimer: ReturnType<typeof window.setTimeout> | null = null;
  const liveUpdateVersions = new Map<string, number>();

  const activeTransfers = computed(() =>
    transfers.value.filter((t) =>
      isActiveTask(t)
    )
  );

  const completedTransfers = computed(() =>
    transfers.value.filter((t) => t.status === "completed")
  );

  function queueTransferRefresh() {
    if (refreshTimer !== null) return;
    refreshTimer = window.setTimeout(() => {
      refreshTimer = null;
      void fetchTransfers();
    }, 100);
  }

  function applyLiveUpdate(id: string, patch: Partial<TransferTask>): boolean {
    const task = transfers.value.find((transfer) => transfer.id === id);
    if (!task) {
      queueTransferRefresh();
      return false;
    }
    Object.assign(task, patch);
    liveUpdateVersions.set(id, ++liveUpdateSequence);
    return true;
  }

  function reconcileTransfers(snapshot: TransferTask[], snapshotSequence: number) {
    const currentById = new Map(transfers.value.map((transfer) => [transfer.id, transfer]));
    transfers.value = snapshot.map((transfer) => {
      const current = currentById.get(transfer.id);
      const liveVersion = liveUpdateVersions.get(transfer.id) ?? 0;
      if (!current) return transfer;
      // Downloads are streamed to the browser. Their live per-file counter can
      // be ahead of the persisted snapshot until the last stream closes.
      const streaming = current.status === "transferring" &&
        (current.direction === "download_from_host" || current.relayStage === "downloading_to_target") &&
        ["accepted","awaiting_acceptance","transferring"].includes(transfer.status);
      if (liveVersion <= snapshotSequence && !streaming) return transfer;

      return {
        ...transfer,
        status: current.status,
        progress: current.progress,
        transferredBytes: current.transferredBytes,
        speedBytesPerSecond: current.speedBytesPerSecond,
        remainingSeconds: current.remainingSeconds,
        completedAt: current.completedAt ?? transfer.completedAt,
        savePath: current.savePath ?? transfer.savePath,
        error: current.error ?? transfer.error,
        relayStage: current.relayStage ?? transfer.relayStage,
        acceptedAt: current.acceptedAt ?? transfer.acceptedAt,
        pausedAt: current.pausedAt ?? transfer.pausedAt,
        files: liveVersion > snapshotSequence ? current.files : transfer.files,
      };
    });
    meter.retain(transfers.value);
  }

  /**
   * Fetch host-wide transfer history only from the desktop shell.
   */
  async function fetchTransfers() {
    if (isTauri()) {
      const requestId = ++latestFetchRequest;
      const snapshotSequence = liveUpdateSequence;
      try {
        const result = await getTransfers();
        if (requestId === latestFetchRequest) {
          reconcileTransfers((result as TransferTask[]).map(task => ({...task, status: displayStatus(task)})), snapshotSequence);
        }
      } catch (err) {
        console.error("[transfers] Failed to fetch transfers:", err);
      } finally {
        if (requestId === latestFetchRequest) hasLoaded.value = true;
      }
      return;
    }

    transfers.value = [];
    hasLoaded.value = true;
  }

  /**
   * Cancel a transfer via the Tauri backend.
   */
  async function cancelTransfer(id: string) {
    if (isTauri()) {
      try {
        const result = await tauriCancelTransfer(id);
        if (!result.success) throw new Error(result.error ?? t("app.cancelTransferFailed"));
      } catch (err) {
        console.error("[transfers] Failed to cancel transfer:", err);
        appStore.pushToast(
          "error",
          t("app.cancelTransferFailed"),
          err instanceof Error ? err.message : undefined
        );
        return false;
      }
    }
    // Update local state
    const task = transfers.value.find((t) => t.id === id);
    if (task) {
      task.status = "cancelled";
      task.speedBytesPerSecond = 0;
      liveUpdateVersions.set(id, ++liveUpdateSequence);
    }
    return true;
  }

  async function pauseTransfer(id: string) {
    if (isTauri()) {
      try {
        const result = await pauseTransferCmd(id);
        if (!result.success) throw new Error(result.error ?? t("app.pauseTransferFailed"));
      } catch (err) {
        console.error("[transfers] Failed to pause transfer:", err);
        appStore.pushToast(
          "error",
          t("app.pauseTransferFailed"),
          err instanceof Error ? err.message : undefined
        );
        return;
      }
    }
    const task = transfers.value.find((t) => t.id === id);
    if (task && task.status === "transferring") {
      task.status = "paused";
      task.speedBytesPerSecond = 0;
      task.pausedAt = new Date().toISOString();
    }
  }

  async function resumeTransfer(id: string) {
    if (isTauri()) {
      try {
        const result = await resumeTransferCmd(id);
        if (!result.success) throw new Error(result.error ?? t("app.resumeTransferFailed"));
      } catch (err) {
        console.error("[transfers] Failed to resume transfer:", err);
        appStore.pushToast(
          "error",
          t("app.resumeTransferFailed"),
          err instanceof Error ? err.message : undefined
        );
        return;
      }
    }
    const task = transfers.value.find((t) => t.id === id);
    if (task && task.status === "paused") {
      task.status = "transferring";
      task.pausedAt = undefined;
    }
  }

  const retrying = new Set<string>();
  async function retryTransfer(id: string) {
    const task = transfers.value.find(t => t.id === id);
    if (!task || !retryableTask(task) || retrying.has(id) || !isTauri()) return false;
    retrying.add(id);
    try {
      const result = await resumeTransferCmd(id);
      if (!result.success) throw new Error(result.error ?? t("app.retryTransferFailed"));
      const current = transfers.value.find(t => t.id === id);
      if (current && current.status === "failed") {
        // Preserve the last acknowledged byte count and a newer socket state.
        current.status = "transferring";
        current.speedBytesPerSecond = 0;
        current.remainingSeconds = undefined;
        current.error = undefined;
        current.retryCount = (current.retryCount ?? 0) + 1;
        liveUpdateVersions.set(id, ++liveUpdateSequence);
      }
      return true;
    } catch (err) {
      appStore.pushToast("error", t("app.retryTransferFailed"), err instanceof Error ? err.message : undefined);
      return false;
    } finally { retrying.delete(id); }
  }

  /**
   * Send files to a device via the Tauri backend (desktop flow).
   */
  async function sendFiles(
    filePaths: string[],
    targetDeviceId: string
  ): Promise<SendTransferResult> {
    if (!isTauri()) {
      throw new Error(t("app.desktopOnlySend"));
    }
    try {
      const result = await sendFilesToDevice(filePaths, targetDeviceId);
      if (!result.success) {
        throw new Error(result.error ?? t("app.createSendFailed"));
      }
      return result;
    } catch (err) {
      console.error("[transfers] Failed to send files:", err);
      throw err;
    }
  }

  /**
   * Queue files (from drag & drop or the file picker) as pending sends.
   */
  function addPendingFiles(
    files: Array<{ name: string; size: number; path?: string }>
  ) {
    pendingFiles.value.push(
      ...files.map((f) => ({
        id: genId("pf"),
        name: f.name,
        size: f.size,
        path: f.path,
      }))
    );
  }

  function removePendingFile(id: string) {
    pendingFiles.value = pendingFiles.value.filter((file) => file.id !== id);
  }

  function clearPendingFiles() {
    pendingFiles.value = [];
  }

  /**
   * Register WebSocket event listeners for real-time transfer updates.
   */
  function setupWebSocketListeners() {
    if (listenersRegistered.value) return;
    listenersRegistered.value = true;

    wsClient.on("transfer.created", () => {
      // The event intentionally contains only a summary. Reload the canonical
      // transfer DTO instead of inserting a partially shaped task.
      queueTransferRefresh();
    });

    // A reconnect can miss events while the desktop socket is down. Reconcile
    // the canonical list as soon as the control channel is back online.
    wsClient.on("connected", () => {
      void fetchTransfers();
    });

    wsClient.on("transfer.started", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "transferring" });
    });

    wsClient.on("transfer.progress", (msg) => {
      const data = msg.payload as {
        transferId: string;
        progress: number;
        transferredBytes: number;
        speedBytesPerSecond: number;
        remainingSeconds?: number;
      };
      applyLiveUpdate(data.transferId, {
        status: "transferring",
        progress: data.progress / 100,
        transferredBytes: data.transferredBytes,
        speedBytesPerSecond: data.speedBytesPerSecond,
        ...(data.remainingSeconds !== undefined ? { remainingSeconds: data.remainingSeconds } : {}),
      });
    });

    wsClient.on("transfer.verifying", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, {
        status: "verifying",
        speedBytesPerSecond: 0,
        remainingSeconds: 0,
        checksumProgress: 0,
      });
    });

    wsClient.on("transfer.checksum_progress", (msg) => {
      const data = msg.payload as {
        transferId: string;
        fileId: string;
        progress: number;
      };
      const task = transfers.value.find((transfer) => transfer.id === data.transferId);
      if (!task) {
        queueTransferRefresh();
        return;
      }
      const progress = Math.min(1, Math.max(0, data.progress ?? 0));
      task.checksumProgress = progress;
      liveUpdateVersions.set(data.transferId, ++liveUpdateSequence);
    });

    wsClient.on("transfer.checksum_ready", (msg) => {
      const data = msg.payload as {
        transferId: string;
        fileId: string;
        checksum: string;
      };
      const task = transfers.value.find((transfer) => transfer.id === data.transferId);
      const file = task?.files.find((entry) => entry.id === data.fileId);
      if (!task || !file) {
        queueTransferRefresh();
        return;
      }
      file.checksum = data.checksum;
      liveUpdateVersions.set(data.transferId, ++liveUpdateSequence);
    });

    wsClient.on("transfer.completed", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, {
        status: "completed",
        progress: 1,
        speedBytesPerSecond: 0,
        remainingSeconds: 0,
        completedAt: new Date().toISOString(),
      });
      queueTransferRefresh();
    });

    wsClient.on("transfer.cancelled", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "cancelled", speedBytesPerSecond: 0 });
      queueTransferRefresh();
    });

    wsClient.on("transfer.failed", (msg) => {
      const data = msg.payload as { transferId: string; error?: string };
      applyLiveUpdate(data.transferId, {
        status: "failed",
        speedBytesPerSecond: 0,
        error: data.error,
      });
      queueTransferRefresh();
    });

    // Phase 3: Bidirectional transfer events
    wsClient.on("transfer.requested", () => {
      queueTransferRefresh();
    });

    wsClient.on("transfer.accepted", (msg) => {
      const data = msg.payload as { transferId: string; acceptedAt?: string };
      applyLiveUpdate(data.transferId, {
        status: "accepted",
        acceptedAt: data.acceptedAt ?? new Date().toISOString(),
      });
      queueTransferRefresh();
    });

    wsClient.on("transfer.rejected", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "rejected", speedBytesPerSecond: 0 });
      queueTransferRefresh();
    });

    wsClient.on("transfer.paused", (msg) => {
      const data = msg.payload as { transferId: string; pausedAt?: string };
      applyLiveUpdate(data.transferId, {
        status: "paused",
        speedBytesPerSecond: 0,
        pausedAt: data.pausedAt ?? new Date().toISOString(),
      });
      queueTransferRefresh();
    });

    wsClient.on("transfer.resumed", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "transferring", pausedAt: undefined });
      queueTransferRefresh();
    });

    wsClient.on("transfer.download_started", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "transferring" });
    });

    wsClient.on("transfer.download_progress", (msg) => {
      const data = msg.payload as DownloadSample;
      const task = transfers.value.find(item => item.id === data.transferId);
      if (!task) { queueTransferRefresh(); return; }
      const next = meter.update(task, data);
      if (next) applyLiveUpdate(data.transferId, next);
    });

    wsClient.on("transfer.relay_stage_changed", (msg) => {
      const data = msg.payload as {
        transferId: string;
        relayStage: TransferTask["relayStage"];
      };
      applyLiveUpdate(data.transferId, { relayStage: data.relayStage });
      queueTransferRefresh();
    });

    wsClient.on("transfer.expired", (msg) => {
      const data = msg.payload as { transferId: string };
      applyLiveUpdate(data.transferId, { status: "expired", speedBytesPerSecond: 0 });
      queueTransferRefresh();
    });

    wsClient.on("transfer.deleted", (msg) => {
      const data = msg.payload as { transferId: string };
      transfers.value = transfers.value.filter((t) => t.id !== data.transferId);
    });
  }

  /**
   * Delete transfer history records. Received files on disk are kept.
   * Optimistically removes the tasks locally, then lets the backend confirm.
   */
  async function removeTransfers(ids: string[]) {
    if (ids.length === 0) return;
    const idSet = new Set(ids);
    transfers.value = transfers.value.filter((t) => !idSet.has(t.id));
    if (isTauri()) {
      try {
        const result = await tauriDeleteTransfers(ids);
        if (!result.success) {
          console.error("[transfers] Failed to delete transfers:", result.error);
          appStore.pushToast(
            "error",
            t("app.deleteTransfersFailed"),
            result.error ?? undefined
          );
          queueTransferRefresh();
        }
      } catch (err) {
        console.error("[transfers] Failed to delete transfers:", err);
        appStore.pushToast(
          "error",
          t("app.deleteTransfersFailed"),
          err instanceof Error ? err.message : undefined
        );
        queueTransferRefresh();
      }
    } else {
      // Web demo: just drop the records locally.
    }
  }

  return {
    // State
    transfers,
    pendingFiles,
    listenersRegistered,
    hasLoaded,
    // Computed
    isLoading,
    activeTransfers,
    completedTransfers,
    // Actions
    fetchTransfers,
    cancelTransfer,
    pauseTransfer,
    resumeTransfer,
    retryTransfer,
    removeTransfers,
    sendFiles,
    addPendingFiles,
    removePendingFile,
    clearPendingFiles,
    setupWebSocketListeners,
  };
});
