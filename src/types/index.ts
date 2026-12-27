export type Platform = "windows" | "macos" | "ios" | "android" | "linux" | "chromeos" | "web";

export type DeviceType = "desktop" | "laptop" | "phone" | "tablet" | "browser";

export interface Device {
  id: string;
  name: string;
  platform: Platform;
  deviceType: DeviceType;
  ip: string;
  online: boolean;
  approved: boolean;
  /** Explicitly persisted by the desktop user. Trusted devices auto-approve on reconnect. */
  trusted: boolean;
  /** ISO timestamp after which a non-trusted approval expires (undefined = one-time/session). */
  approvedUntil?: string;
  lastSeenAt: string;
}

export interface TransferFile {
  id: string;
  name: string;
  size: number;
  mimeType?: string;
  checksum?: string;
  /** Desktop receipt only. Never serialized to a network peer. */
  savedPath?: string | null;
}

export type TransferStatus =
  | "pending"
  | "waiting"
  | "requesting"
  | "awaiting_acceptance"
  | "accepted"
  | "transferring"
  | "paused"
  | "verifying"
  | "completed"
  | "rejected"
  | "expired"
  | "cancelled"
  | "failed";

export type TransferDirection = "upload_to_host" | "download_from_host" | "relay";

export type RelayStage =
  | "uploading_to_host"
  | "waiting_for_target"
  | "downloading_to_target"
  | "completed";

export interface TransferTask {
  /** Host-only distribution identity, never advertised to the other recipients. */
  dispatchId?: string | null;
  dispatchAttempt?: number | null;
  id: string;
  direction: TransferDirection;
  sourceDeviceId: string;
  targetDeviceId: string;
  files: TransferFile[];
  totalBytes: number;
  transferredBytes: number;
  speedBytesPerSecond: number;
  remainingSeconds?: number;
  progress: number;
  status: TransferStatus;
  createdAt: string;
  completedAt?: string;
  savePath?: string;
  error?: string;
  relayStage?: RelayStage;
  acceptedAt?: string;
  expiresAt?: string;
  pausedAt?: string;
  chunkTotal?: number;
  chunkDone?: number;
  chunkSize?: number;
  startedAt?: string;
  retryCount?: number;
  protocol?: string;
  /** 0..1 fraction of the SHA-256 verification completed. */
  checksumProgress?: number;
}

export type ThemeMode = "light" | "dark" | "system";

export type ToastKind = "success" | "error" | "info" | "warning";

export interface AppState {
  serverRunning: boolean;
  networkName: string;
  localIp: string;
  deviceName: string;
  connectionToken: string;
}
