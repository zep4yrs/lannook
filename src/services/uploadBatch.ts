import {
  cancelTransferApi, createRelay, createTransfer, getResumeInfo,
  HttpError, resumeTransferApi, type TransferCreated,
} from "./api";
import { checkpointBytes, FileUploader, timed, type UploadProgress } from "./upload";

export type BatchPhase = "ready" | "creating" | "checking" | "uploading" | "verifying"
  | "interrupted" | "stopping" | "cancelled" | "completed";
export type FilePhase = "waiting" | "uploading" | "retrying" | "staged" | "failed" | "completed";
export type SendIssue = "network" | "permission" | "expired" | "paused" | "server"
  | "changed" | "confirm" | "cancelFailed" | "fileUnavailable";

export interface BatchView {
  phase: BatchPhase;
  statuses: FilePhase[];
  index: number;
  progress: UploadProgress | null;
  issue?: SendIssue;
}

export interface SendDestination {
  sourceId: string;
  targetId: string;
  relay: boolean;
}

const inProgress: BatchPhase[] = ["creating", "checking", "uploading", "verifying", "stopping"];
export function batchBusy(phase?: BatchPhase) {
  return phase !== undefined && inProgress.includes(phase);
}

function uploadIssue(error: unknown, verifying: boolean): SendIssue {
  if (error instanceof HttpError) {
    if ([401, 403].includes(error.status)) return "permission";
    if (error.code === "TRANSFER_PAUSED") return "paused";
    if (error.status === 404 || error.code === "TRANSFER_CANCELLED") return "expired";
    return "server";
  }
  if (error instanceof Error && ["NotFoundError", "NotReadableError"].includes(error.name)) {
    return "fileUnavailable";
  }
  return verifying ? "confirm" : "network";
}

/**
 * One immutable file selection, one device, one host-side ID. Keep File objects
 * in memory only. Losing a page must not leave a durable copy or silently pair
 * the next browser session's files with someone else's transfer.
 */
export class UploadBatch {
  private created?: TransferCreated;
  private uploader?: FileUploader;
  private controller?: AbortController;
  private execution?: Promise<void>;
  private stopping?: Promise<void>;
  private stopped = false;
  private disposed = false;
  private readonly files: File[];
  readonly destination: Readonly<SendDestination>;
  readonly total: number;
  private snapshot: BatchView;

  constructor(files: File[], destination: SendDestination, private readonly token: string,
              private readonly onChange: (view: BatchView) => void) {
    if (!files.length || !destination.targetId || !token) throw new Error("Missing batch input");
    this.files = [...files];
    this.total = files.reduce((sum, file) => sum + file.size, 0);
    this.destination = Object.freeze({ ...destination });
    this.snapshot = { phase: "ready", statuses: files.map(() => "waiting"), index: -1, progress: null };
  }

  get view(): Readonly<BatchView> { return this.snapshot; }
  get id() { return this.created?.transferId; }
  ownsSession(token: string | null, device: string | null) {
    return this.token === token && this.destination.sourceId === device;
  }

  private emit(change: Partial<BatchView>, status?: FilePhase) {
    if (this.disposed) return;
    const next = {...this.snapshot, ...change};
    if (status && next.index >= 0 && next.statuses[next.index] !== status) {
      next.statuses = [...next.statuses];
      next.statuses[next.index] = status;
    }
    this.snapshot = next;
    this.onChange(next);
  }

  private validReceipt(created: TransferCreated) {
    if (!created?.transferId || !Array.isArray(created.files) || created.files.length !== this.files.length) return false;
    const ids = new Set<string>();
    for (const [i, f] of created.files.entries()) {
      if (!f?.id || ids.has(f.id) || !Number.isSafeInteger(f.chunkSize) || f.chunkSize <= 0 ||
          f.totalChunks !== Math.ceil(this.files[i].size / f.chunkSize)) return false;
      ids.add(f.id);
    }
    return true;
  }

  start(): Promise<void> {
    if (this.execution) return this.execution;
    if (this.disposed || this.stopping || this.stopped ||
        !["ready", "interrupted"].includes(this.snapshot.phase)) return Promise.resolve();
    this.controller = new AbortController();
    this.execution = this.run(this.controller.signal).finally(() => {
      this.execution = undefined;
      this.controller = undefined;
      this.uploader = undefined;
    });
    return this.execution;
  }

  private async run(signal: AbortSignal) {
    let current = -1;
    try {
      const retry = !!this.created;
      this.emit({phase: retry ? "checking" : "creating", issue: undefined, index: -1});
      if (!this.created) {
        const meta = this.files.map(f => ({name: f.name, size: f.size, mimeType: f.type || undefined}));
        const dest = this.destination;
        // During create, cancellation waits for the ID to clean it up. A
        // cancelled response cannot fall through to the first chunk.
        this.created = await timed(s => dest.relay
          ? createRelay(meta, dest.sourceId, dest.targetId, this.token, s)
          : createTransfer(meta, this.token, s));
      }
      if (this.stopped) return;
      const receipt = this.created;
      if (!this.validReceipt(receipt)) {
        this.emit({phase:"interrupted", issue:"changed"});
        return;
      }

      const id = receipt.transferId;
      let checkpoints = this.files.map((): number[] => []);
      if (retry) {
        const info = await timed(s => getResumeInfo(id, this.token, s), signal);
        if (this.stopped) return;
        if (info.transferId !== id || info.files?.length !== this.files.length ||
            info.totalBytes !== this.total || info.direction !== (this.destination.relay ? "relay" : "receive")) {
          this.emit({phase:"interrupted", issue:"changed"});
          return;
        }
        if (["cancelled","failed","rejected","expired"].includes(info.status)) {
          this.emit({ phase:"interrupted", issue:"expired" });
          return;
        }
        const byId = new Map(info.files.map(file => [file.fileId, file]));
        checkpoints = [];
        for (const [i, part] of receipt.files.entries()) {
          const remote = byId.get(part.id);
          if (!remote || remote.size !== this.files[i].size || remote.totalChunks !== part.totalChunks ||
              !Array.isArray(remote.completedChunks)) {
            this.emit({phase:"interrupted", issue:"changed"});
            return;
          }
          try { checkpointBytes(remote.completedChunks, remote.size, part.chunkSize); }
          catch { this.emit({phase:"interrupted", issue:"changed"}); return; }
          checkpoints.push(remote.completedChunks);
        }
        if (info.status === "completed") { this.finish(); return; }
        if (info.status === "paused") {
          await timed(s => resumeTransferApi(id, this.token, s), signal);
          if (this.stopped) return;
        }
      }

      let stagedBytes = 0;
      const statuses: FilePhase[] = receipt.files.map((f,i) => {
        const {completed} = checkpointBytes(checkpoints[i], this.files[i].size, f.chunkSize);
        if (completed.size !== f.totalChunks) return "waiting";
        stagedBytes += this.files[i].size;
        return "staged";
      });
      this.emit({phase: "uploading", statuses, progress:null});
      const sending = new FileUploader(this.token, p => {
        if (!this.stopped) this.emit({progress:p, index:current}, p.status === "retrying" ? "retrying" : "uploading");
      });
      this.uploader = sending;
      sending.beginTransfer(this.total, stagedBytes);
      for (const [i, file] of this.files.entries()) {
        if (this.stopped) return;
        if (statuses[i] === "staged") continue;
        current = i;
        this.emit({index:i}, "uploading");
        const part = receipt.files[i];
        await sending.uploadFile(id, file, part.id, part.chunkSize, checkpoints[i]);
        if (this.stopped) return;
        this.emit({}, "staged");
      }
      current = -1;
      this.emit({phase:"verifying", index:-1});
      await sending.complete(id);
      if (!this.stopped) this.finish();
    } catch (error) {
      if (!this.stopped) {
        const issue = uploadIssue(error, this.snapshot.phase === "verifying");
        this.emit({phase:"interrupted", issue, index:current}, current >= 0 ? "failed" : undefined);
      }
    }
  }

  private finish() {
    this.emit({phase:"completed", index:-1, issue:undefined, statuses:this.files.map(()=>"completed")});
  }

  cancel(): Promise<void> {
    if (this.stopping) return this.stopping;
    if (["completed","cancelled","verifying"].includes(this.snapshot.phase)) return Promise.resolve();
    this.stopped = true;
    this.emit({ phase:"stopping", issue:undefined });
    this.uploader?.cancel();
    this.controller?.abort();
    this.stopping = this.cancelRemote().finally(() => { this.stopping = undefined; });
    return this.stopping;
  }

  private async cancelRemote() {
    await this.execution;
    try {
      if (this.created?.transferId) {
        const id = this.created.transferId;
        const result = await timed(s => cancelTransferApi(id, this.token, s), undefined, 10_000);
        if (result?.status === "completed") { this.finish(); return; }
      }
      this.emit({phase:"cancelled", progress:null, index:-1});
    } catch (error) {
      if (error instanceof HttpError && error.status === 404) {
        this.emit({phase:"cancelled", progress:null, index:-1});
        return;
      }
      this.stopped = false;
      this.emit({phase:"interrupted", issue:"cancelFailed", index:-1});
    }
  }

  // A disconnected or replaced session must not issue further commands.
  dispose() {
    this.disposed = true;
    this.stopped = true;
    this.controller?.abort();
    this.uploader?.cancel();
  }
}
