import {
  HttpError,
  uploadChunkWithProgress,
  getCompletedChunks,
  completeTransfer,
  cancelTransferApi,
} from "./api";

const DEFAULT_CHUNK_SIZE = 512 * 1024;
const PROGRESS_INTERVAL_MS = 100;
const EMA_ALPHA = 0.35;
const MAX_AUTO_RETRIES = 2;
const AUTO_RETRY_BASE_DELAY_MS = 800;

// Older phone webviews lack AbortSignal.timeout and AbortSignal.any.
export async function timed<T>(
  run: (signal: AbortSignal) => Promise<T>,
  signal?: AbortSignal,
  timeout = 20_000,
): Promise<T> {
  if (signal?.aborted) throw new Error("cancelled");
  const timer = new AbortController();
  const abort = () => timer.abort();
  const handle = setTimeout(abort, timeout);
  signal?.addEventListener("abort", abort, {once: true});
  try {
    return await run(timer.signal);
  } finally {
    clearTimeout(handle);
    signal?.removeEventListener("abort", abort);
  }
}

export function checkpointBytes(indices: number[], fileSize: number, chunkSize: number) {
  if (!Number.isSafeInteger(chunkSize) || chunkSize < 1) throw new Error("Invalid chunk size");
  const total = Math.ceil(fileSize / chunkSize);
  const completed = new Set<number>();
  let bytes = 0;
  for (const index of indices) {
    if (!Number.isSafeInteger(index) || index < 0 || index >= total) throw new Error("Invalid checkpoint");
    if (completed.has(index)) continue;
    completed.add(index);
    bytes += Math.min(chunkSize, fileSize - index * chunkSize);
  }
  return { bytes, completed };
}

export interface UploadProgress {
  fileName: string;
  transferredBytes: number;
  totalBytes: number;
  progress: number;
  speedBytesPerSecond: number;
  remainingSeconds: number | null;
  elapsedSeconds: number;
  status:
    | "uploading"
    | "retrying"
    | "verifying"
    | "completed"
    | "cancelled"
    | "failed";
  error?: string;
}

/**
 * One uploader represents one logical transfer, even when it contains several
 * files. Keeping telemetry at that scope prevents the progress bar, speed and
 * remaining time from resetting at every file boundary.
 */
export class FileUploader {
  private cancelled = false;
  private controller = new AbortController();
  private readonly sessionToken: string;
  private readonly onProgress: (p: UploadProgress) => void;
  private transferTotalBytes = 0;
  private transferredBeforeCurrentFile = 0;
  private transferStartedAt = 0;
  private samples: Array<{ at: number; bytes: number }> = [];
  private lastProgressAt = 0;
  private lastConfirmed = 0;
  private smoothedSpeed = 0;
  private autoRetriesLeft = MAX_AUTO_RETRIES;

  constructor(sessionToken: string, onProgress: (p: UploadProgress) => void) {
    this.sessionToken = sessionToken;
    this.onProgress = onProgress;
  }

  beginTransfer(totalBytes: number, completedBytes = 0): void {
    this.transferTotalBytes = Math.max(totalBytes, 0);
    this.transferredBeforeCurrentFile = Math.min(this.transferTotalBytes, Math.max(completedBytes, 0));
    this.transferStartedAt = Date.now();
    this.samples = [];
    this.lastProgressAt = 0;
    this.smoothedSpeed = 0;
    this.autoRetriesLeft = MAX_AUTO_RETRIES;
  }

  async uploadFile(
    transferId: string,
    file: File,
    fileId?: string,
    chunkSize = DEFAULT_CHUNK_SIZE,
    checkpoint?: number[]
  ): Promise<void> {
    if (this.cancelled) throw new Error("cancelled");
    if (!this.transferStartedAt) this.beginTransfer(file.size);

    this.autoRetriesLeft = MAX_AUTO_RETRIES;
    this.lastConfirmed = 0;
    while (true) {
      try {
        await this.uploadFileOnce(transferId, file, fileId, chunkSize, checkpoint);
        return;
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        if (this.cancelled || message === "cancelled") throw error;
        // XHR can report all bytes sent before the server rejects or pauses
        // this chunk. Once interrupted, show acknowledged progress only.
        this.emitProgress(file.name, this.lastConfirmed, file.size, true, "failed");
        if (error instanceof HttpError && error.status < 500 && ![408, 429].includes(error.status)) throw error;
        if (this.autoRetriesLeft <= 0) throw error;
        checkpoint = undefined;
        // A failed file re-enters from its chunk checkpoint, so a retry only
        // resends what the network actually lost.
        this.autoRetriesLeft -= 1;
        this.emitProgress(file.name, this.lastConfirmed, file.size, true, "retrying");
        await this.sleep(AUTO_RETRY_BASE_DELAY_MS);
      }
    }
  }

  private async uploadFileOnce(
    transferId: string,
    file: File,
    fileId: string | undefined,
    chunkSize: number,
    checkpoint?: number[]
  ): Promise<void> {
    if (this.cancelled) throw new Error("cancelled");
    const safeChunkSize = chunkSize;
    const totalChunks = Math.ceil(file.size / safeChunkSize);
    // A failed checkpoint read is not an empty checkpoint. Wait until the
    // host can say what it kept, especially after losing a chunk response.
    const completedChunks = checkpoint ?? await timed(
      signal => getCompletedChunks(transferId, this.sessionToken, fileId, signal),
      this.controller.signal,
    );
    if (this.cancelled) throw new Error("cancelled");
    const { bytes, completed } = checkpointBytes(completedChunks, file.size, safeChunkSize);
    this.lastConfirmed = bytes;
    let fileTransferredBytes = bytes;

    this.emitProgress(file.name, fileTransferredBytes, file.size, true);

    for (let index = 0; index < totalChunks; index += 1) {
      if (this.cancelled) throw new Error("cancelled");
      if (completed.has(index)) continue;

      const start = index * safeChunkSize;
      const end = Math.min(start + safeChunkSize, file.size);
      const buffer = await file.slice(start, end).arrayBuffer();
      const completedBeforeChunk = fileTransferredBytes;

      if (this.cancelled) throw new Error("cancelled");
      await uploadChunkWithProgress(
        transferId, index, buffer, this.sessionToken,
        (loaded, total) => {
          if (!this.cancelled) {
            const chunkBytes = Math.max(0, Math.min(loaded, total, end - start));
            this.emitProgress(file.name, completedBeforeChunk + chunkBytes, file.size);
          }
        },
        fileId, this.controller.signal,
      );
      if (this.cancelled) throw new Error("cancelled");
      fileTransferredBytes = completedBeforeChunk + (end - start);
      this.lastConfirmed = fileTransferredBytes;
      this.emitProgress(file.name, fileTransferredBytes, file.size, true);
    }

    // The last chunk already reported this file. Advance the offset only once.
    this.transferredBeforeCurrentFile += file.size;
  }

  async complete(transferId: string): Promise<void> {
    if (this.cancelled) throw new Error("cancelled");
    await timed(signal => completeTransfer(transferId, this.sessionToken, signal), this.controller.signal, 180_000);
  }

  private emitProgress(
    fileName: string,
    fileTransferredBytes: number,
    fileSize: number,
    force = false,
    status: UploadProgress["status"] = "uploading"
  ): void {
    const now = Date.now();
    if (!force && now - this.lastProgressAt < PROGRESS_INTERVAL_MS) return;

    const totalBytes = this.transferTotalBytes || fileSize;
    const transferredBytes = Math.min(
      totalBytes,
      Math.max(0, this.transferredBeforeCurrentFile + fileTransferredBytes)
    );
    this.samples.push({ at: now, bytes: transferredBytes });
    this.samples = this.samples.filter((sample) => now - sample.at <= 3_000);

    const first = this.samples[0];
    const last = this.samples[this.samples.length - 1];
    const elapsedSeconds = first ? (last.at - first.at) / 1000 : 0;
    const rawSpeedBytesPerSecond =
      elapsedSeconds > 0 ? Math.max(0, (last.bytes - first.bytes) / elapsedSeconds) : 0;
    // EMA smoothing mirrors the desktop SpeedTracker so telemetry does not
    // jitter between chunk boundaries or drop to zero mid-stream.
    if (rawSpeedBytesPerSecond > 0) {
      this.smoothedSpeed =
        this.smoothedSpeed === 0
          ? rawSpeedBytesPerSecond
          : EMA_ALPHA * rawSpeedBytesPerSecond + (1 - EMA_ALPHA) * this.smoothedSpeed;
    } else if (this.samples.length < 2) {
      this.smoothedSpeed = 0;
    }
    const speedBytesPerSecond = this.smoothedSpeed;
    const remainingBytes = Math.max(0, totalBytes - transferredBytes);
    const remainingSeconds =
      speedBytesPerSecond > 0 && remainingBytes > 0
        ? Math.ceil(remainingBytes / speedBytesPerSecond)
        : null;

    this.lastProgressAt = now;
    this.onProgress({
      fileName,
      transferredBytes,
      totalBytes,
      progress: totalBytes === 0 ? 100 : (transferredBytes / totalBytes) * 100,
      speedBytesPerSecond: Math.round(speedBytesPerSecond),
      remainingSeconds,
      elapsedSeconds: Math.max(0, Math.floor((now - this.transferStartedAt) / 1_000)),
      status,
    });
  }

  private sleep(ms: number): Promise<void> {
    const signal = this.controller.signal;
    return new Promise((resolve) => {
      const wake = () => {
        clearTimeout(handle);
        signal.removeEventListener("abort", wake);
        resolve();
      };
      const handle = setTimeout(wake, ms);
      signal.addEventListener("abort", wake, {once: true});
      if (signal.aborted) wake();
    });
  }

  async cancelTransfer(transferId: string): Promise<void> {
    this.cancel();
    await timed(signal => cancelTransferApi(transferId, this.sessionToken, signal));
  }

  cancel(): void {
    this.cancelled = true;
    this.controller.abort();
  }
}
