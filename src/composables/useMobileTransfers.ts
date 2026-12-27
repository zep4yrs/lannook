import { computed, onUnmounted, ref, watch, type Ref } from "vue";
import { getMyTransfers, cancelTransferApi, pauseTransferApi } from "@/services/api";
import { wsClient, type WsMessage } from "@/services/websocket";
import { useLocale } from "@/i18n";
import type { TransferTask, TransferStatus } from "@/types";
import { DownloadMeter, type DownloadSample } from "@/utils/dispatch";
import { isActiveTask } from "@/utils/transferState";
import { mergeBrowserTransfer, asTimestamp } from "@/utils/browserTransfers";
import { useBrowserSend } from "./useBrowserSend";

interface Options {
  sessionToken: Ref<string | null>;
  isApproved: Ref<boolean>;
}

/** Only the browser's own receipts. Never read the host-side Pinia history here. */
export function useMobileTransfers({sessionToken,isApproved}:Options) {
  const { t } = useLocale();
  const activeSend = useBrowserSend();
  const transfers = ref<TransferTask[]>([]);
  const loading = ref(false);
  const loaded = ref(false);
  const busy = ref("");
  const error = ref("");
  const actionError = ref("");
  const meter = new DownloadMeter();
  let generation = 0;
  let tick = 0;
  let scheduled = 0;
  let disposed = false;
  let queue = false;
  const versions = new Map<string,number>();

  function ready() {
    return !disposed && !!sessionToken.value && isApproved.value && !document.hidden;
  }
  function schedule() {
    if (!ready() || scheduled) return;
    scheduled = window.setTimeout(() => {scheduled=0; void refresh();},140);
  }
  async function refresh() {
    const token = sessionToken.value;
    if (!token || !ready()) return;
    if (loading.value) { queue = true; return; }
    const sequence = generation;
    const started = tick;
    loading.value = true;
    try {
      const response = await getMyTransfers(token);
      if (sequence !== generation) return;
      if (!Array.isArray(response.transfers)) throw new Error(t("mobile.loadStatusFailed"));
      const current = new Map(transfers.value.map(row => [row.id,row]));
      const list = (response.transfers as TransferTask[]).map(row =>
        mergeBrowserTransfer(row,current.get(row.id),(versions.get(row.id) ?? 0) > started));
      transfers.value = list.sort((a,b) => asTimestamp(b.createdAt) - asTimestamp(a.createdAt));
      const ids = new Set(list.map(row => row.id));
      for (const id of versions.keys()) if (!ids.has(id)) versions.delete(id);
      meter.retain(list);
      error.value = "";
    } catch (reason) {
      if (sequence === generation) error.value = reason instanceof Error ? reason.message : t("mobile.loadStatusFailed");
    } finally {
      if (sequence === generation) {
        loading.value = false;
        loaded.value = true;
        if (queue) { queue=false; schedule(); }
      }
    }
  }
  function find(message:WsMessage) {
    if (!ready()) return;
    const id = message.payload?.transferId;
    if (typeof id !== "string") return;
    const row = transfers.value.find(item=>item.id===id);
    if (!row) {schedule();return;}
    return row;
  }
  function apply(row:TransferTask, patch:Partial<TransferTask>) {
    Object.assign(row,patch);
    versions.set(row.id,++tick);
  }
  function progress(message: WsMessage) {
    const row=find(message);
    if (!row || !isActiveTask(row) || row.status==="paused" || row.status==="verifying") return;
    const data = message.payload!;
    if (message.type==="transfer.download_progress") {
      const patch=meter.update(row,data as unknown as DownloadSample);
      if (patch) apply(row,patch);
      return;
    }
    const bytes = typeof data.transferredBytes==="number" ? data.transferredBytes
      : typeof data.progress==="number" ? row.totalBytes * data.progress / 100 : 0;
    if (!Number.isFinite(bytes) || bytes<row.transferredBytes) return;
    const done = Math.min(bytes,row.totalBytes);
    apply(row,{status:"transferring",transferredBytes:done,progress:row.totalBytes ? done/row.totalBytes : 0,
      speedBytesPerSecond:Math.max(0,Number(data.speedBytesPerSecond)||0),
      remainingSeconds:typeof data.remainingSeconds==="number" ? data.remainingSeconds : undefined});
  }
  const status = (next: TransferStatus) => (message: WsMessage) => {
    const row=find(message);
    if (!row) return;
    if (!isActiveTask(row)) { if (next==="transferring" && row.status==="failed") schedule(); return; }
    if (next==="transferring" && row.status==="paused" && message.type!=="transfer.resumed") return;
    if (row.direction==="relay" && message.type==="transfer.download_started") {
      row.relayStage="downloading_to_target"; row.transferredBytes=0;row.progress=0;
    }
    apply(row,{status:next,speedBytesPerSecond:0,remainingSeconds:undefined,
      ...(next==="completed" ? {completedAt:new Date().toISOString(),progress:1,transferredBytes:row.totalBytes} : {})});
    if (!isActiveTask(row)) schedule();
  };
  const events:Record<string,(message:WsMessage)=>void> = {
    "connected":schedule,"transfer.created":schedule,"transfer.requested":schedule,"transfer.deleted":schedule,
    "transfer.progress":progress,"transfer.download_progress":progress,
    "transfer.accepted":status("accepted"), "transfer.started":status("transferring"),
    "transfer.download_started":status("transferring"), "transfer.paused":status("paused"),
    "transfer.resumed":status("transferring"), "transfer.verifying":status("verifying"),
    "transfer.completed":status("completed"), "transfer.cancelled":status("cancelled"),
    "transfer.failed":status("failed"),"transfer.expired":status("expired"),"transfer.rejected":status("rejected"),
  };
  async function control(row:TransferTask, action:"pause"|"resume"|"cancel") {
    const token=sessionToken.value;
    if (!token || !ready() || busy.value || !isActiveTask(row)) return;
    const sequence=generation;
    const local=activeSend.value?.id===row.id ? activeSend.value : null;
    busy.value=row.id;
    actionError.value="";
    try {
      if (action==="pause") await pauseTransferApi(row.id,token);
      else if (action==="resume") {
        // Only the live sender has the original File handles needed to resume.
        if (!local?.canResume) throw new Error(t("history.originalTab"));
        void local.resume();
      } else if (local) await local.cancel();
      else await cancelTransferApi(row.id,token);
      if (sequence===generation) await refresh();
    } catch (reason) {
      if (sequence===generation) actionError.value=reason instanceof Error ? reason.message : t("mobile.transferOperationFailed");
    } finally {
      if (sequence===generation) busy.value="";
    }
  }
  const active = computed(()=>transfers.value.filter(isActiveTask));
  const interval = window.setInterval(() => {
    if (ready() && !loading.value && (active.value.length || error.value || wsClient.getState()!=="open")) void refresh();
  },4000);
  document.addEventListener("visibilitychange",schedule);
  for (const [name, handler] of Object.entries(events)) wsClient.on(name,handler);
  watch([sessionToken,isApproved], () => {
    ++generation;
    queue=false;loading.value=false;loaded.value=false;busy.value="";
    transfers.value=[];versions.clear();meter.retain([]);
    error.value="";actionError.value="";
    void refresh();
  },{immediate:true});
  onUnmounted(() => {
    disposed=true;generation++;
    window.clearInterval(interval);window.clearTimeout(scheduled);
    document.removeEventListener("visibilitychange",schedule);
    for (const [name, handler] of Object.entries(events)) wsClient.off(name,handler);
  });
  return { transfers, active, error, loading, loaded, busy, actionError, control, refresh, activeSend };
}
