import { invoke } from "@tauri-apps/api/core";
import { translate } from "@/i18n";

export type PeerPhase = "idle" | "starting" | "inviting" | "connecting" | "review" | "confirming" | "ready" | "ended";
export type Tool = "direct" | "drive" | "clipboard";
export type ReceiptState = "offered" | "sending" | "receiving" | "completed" | "declined" | "cancelled" | "failed";
export interface Features {
  folder: string | null;
  shareId: string | null;
  editable: boolean;
  clipboard: boolean;
}
export interface PeerReceipt {
  id: string;
  incoming: boolean;
  via: Tool;
  createdAt: number;
  status: ReceiptState;
  files: { name: string; size: number }[];
  bytes: number;
  total: number;
  message: string | null;
}
export interface PeerSnapshot {
  generation: number;
  phase: PeerPhase;
  alias: string;
  partner: string;
  internet: boolean;
  invite: string;
  confirmation: string;
  problem: string;
  receiveFolder:string;
  expires: number;
  local: Features;
  remote: Features;
  route: "direct" | "relay" | "pending";
  latency: number | null;
  clipboardWarning: string;
  watchSupported: boolean;
  mappingSupported: boolean;
  mounted: string | null;
  receipts: PeerReceipt[];
}
export interface Entry {
  name:string; directory:boolean; size:number; modified:number; revision:string;
}
export interface DocumentContents {
  text: string;
  digest: string;
  revision: string;
}
export type PeerCommand =
  | {kind:"status" | "disconnect" | "unmount"}
  | {kind:"sendClipboard"; version:string}
  | {kind:"invite"; alias:string; internet:boolean}
  | {kind:"join"; alias:string; invite:string; internet:boolean}
  | {kind:"decide"; allow:boolean}
  | {kind:"send"; paths:string[]}
  | {kind:"accept" | "decline" | "cancel" | "reveal" | "copyFiles"; id:string}
  | {kind:"share"; path:string|null; editable:boolean}
  | {kind:"permission"; share:string; editable:boolean}
  | {kind:"mount"; share:string}
  | {kind:"setClipboard"; enabled:boolean}
  | {kind:"fetch"; share:string; path:string; revision:string};

export interface ClipboardSelection { version:string; files:PeerReceipt["files"]; total:number }
type Query =
  | {kind:"inspectClipboard"}
  | {kind:"list"; share:string; path:string}
  | {kind:"readText"; share:string; path:string; revision:string}
  | {kind:"saveText"; share:string; path:string; revision:string; text:string; digest:string};

export function emptySnapshot():PeerSnapshot {
  const flags = () => ({folder:null,shareId:null,editable:false,clipboard:false});
  return {generation:0,phase:"idle",alias:"",partner:"",internet:false,invite:"",confirmation:"",
    problem:"",receiveFolder:"",expires:0,local:flags(),remote:flags(),route:"pending",latency:null,clipboardWarning:"",
    watchSupported:false,mappingSupported:false,mounted:null,receipts:[]};
}
export function peerAction(generation:number, action:PeerCommand):Promise<PeerSnapshot> {
  return invoke("peer_action",{generation,action});
}
export function peerQuery<T>(generation:number, action:Query):Promise<T> {
  return invoke("peer_action",{generation,action});
}

export function peerIssue(cause:unknown) {
  const message=String(cause);
  // Do not put raw backend paths, invitation text or transport diagnostics in a toast.
  const reasons:[RegExp,string][]=[
    [/File changed|source changed|changed after|no longer match/i,"conflict"],
    [/WebClient|mapping is not|drive letters/i,"webclient"],
    [/manualOnly/i,"manualOnly"],
    [/changed.*copy|clipboard changed/i,"clipboardChanged"],
    [/copy files in|no files to copy/i,"copyFirst"],
    [/clipboard|handoff/i,"checkClipboard"],
    [/declin/i,"denied"],
    [/expired|timed out|timeout/i,"timeout"],
    [/invitation|private address|endpoint mode|invalid endpoint/i,"badInvite"],
    [/private network/i,"noLan"],
    [/rendezvous|relay|failed to connect|no route|discovery/i,"offline"],
    [/closed|peer left|device left|not connected|no longer active/i,"closed"],
    [/UTF-8|document too large/i,"notText"],
    [/too many outstanding/i,"tooMany"],
    [/distinct names/i,"duplicate"],
    [/256 files|too large|exceed/i,"tooLarge"],
    [/5000 items/i,"manyItems"],
    [/receive folder|not enough space|os error 112/i,"checkSpace"],
    [/directory|linked|folder|absolute local|network and device|regular local|permitted|file name/i,"notAllowed"],
    [/integrity|verification|incomplete/i,"incomplete"],
    [/share has ended|shared folder changed/i,"revoked"],
    [/device name/i,"alias"],
  ];
  return translate("peer.error."+(reasons.find(([pattern])=>pattern.test(message))?.[1] ?? "other"));
}

export function openReceipts(rows:PeerReceipt[]) {
  const priority=(r:PeerReceipt) => r.status==="offered" && r.incoming ? 0 :
    ["receiving","sending","offered"].includes(r.status) ? 1 : 2;
  return rows.slice().sort((a,b)=>priority(a)-priority(b)||b.createdAt-a.createdAt);
}
export function detectMode(text:string):boolean | null {
  const key=text.trim();
  return key.startsWith("LN1.R.") ? true : key.startsWith("LN1.L.") ? false : null;
}
export function progress(row:PeerReceipt) {
  if (row.status==="completed") return 100;
  if (!row.total) return 0;
  return Math.min(99,Math.max(0,Math.floor(row.bytes / row.total * 100)));
}
