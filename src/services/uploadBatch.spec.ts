import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "./api";
import { checkpointBytes } from "./upload";
import { UploadBatch, type BatchView } from "./uploadBatch";

vi.mock("./api", async importOriginal => {
  const original = await importOriginal<typeof import("./api")>();
  return {
    ...original,
    createTransfer: vi.fn(), createRelay: vi.fn(), getCompletedChunks: vi.fn(),
    uploadChunkWithProgress: vi.fn(), getResumeInfo: vi.fn(), completeTransfer: vi.fn(),
    resumeTransferApi: vi.fn(), cancelTransferApi: vi.fn(),
  };
});

const host = {sourceId:"phone", targetId:"desktop", relay:false};
const first = new File(["abc"],"notes.txt");
const second = new File(["defg"],"notes.txt");
const fields = [
  { id:"one", name:first.name, chunkSize:3, totalChunks:1 },
  { id:"two", name:second.name, chunkSize:3, totalChunks:2 },
];
const transfer = {transferId:"batch-one", files: fields};
const resume: api.ResumeInfo = {
  transferId:transfer.transferId, direction:"receive", status:"transferring",
  totalBytes:7, transferredBytes:6,
  // SQL row order is not a reliable key; the original server ID is.
  files: [
    {fileId:"two", fileName:second.name, size:4, completedChunks:[0], totalChunks:2, status:"transferring"},
    {fileId:"one", fileName:first.name, size:3, completedChunks:[0], totalChunks:1, status:"transferring"},
  ],
};

function fixture(destination = host, files = [first, second]) {
  const changes: BatchView[] = [];
  const job = new UploadBatch(files, destination, "session-A", view => changes.push(view));
  return {job, changes};
}

const send = vi.mocked(api.uploadChunkWithProgress);
const finish = vi.mocked(api.completeTransfer);
const create = vi.mocked(api.createTransfer);
const info = vi.mocked(api.getResumeInfo);

beforeEach(() => {
  vi.resetAllMocks();
  create.mockResolvedValue(transfer);
  vi.mocked(api.createRelay).mockResolvedValue(transfer);
  vi.mocked(api.cancelTransferApi).mockResolvedValue({status:"cancelled"});
  vi.mocked(api.getCompletedChunks).mockResolvedValue([]);
  send.mockResolvedValue(undefined);
  finish.mockResolvedValue({success:true});
  info.mockResolvedValue(resume);
});

describe("phone upload batch", () => {
  it("does not count a completed file twice or use the filename as an ID", async () => {
    const {job, changes} = fixture();
    await Promise.all([job.start(),job.start()]);
    expect(job.view.phase).toBe("completed");
    expect(create).toHaveBeenCalledTimes(1);
    expect(send.mock.calls.map(args=>[args[5],args[1]])).toEqual([["one",0],["two",0],["two",1]]);
    expect(changes.filter(v=>v.index===0).map(v=>v.progress?.transferredBytes ?? 0)).not.toContain(6);
    expect(Math.max(...changes.filter(v=>v.index===0).map(v=>v.progress?.transferredBytes ?? 0))).toBe(3);
    expect(finish).toHaveBeenCalledTimes(1);
    expect(changes.find(v=>v.phase==="verifying")?.statuses).toEqual(["staged","staged"]);
    await job.start();
    expect(finish).toHaveBeenCalledTimes(1);
  });

  it("retains the failed item and resumes only the missing tail of the original transfer", async () => {
    const {job} = fixture();
    send.mockResolvedValueOnce(undefined).mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new api.HttpError(409,"Paused","TRANSFER_PAUSED"));
    await job.start();
    expect(job.view).toMatchObject({phase:"interrupted",issue:"paused",statuses:["staged","failed"]});
    expect(finish).not.toHaveBeenCalled();
    expect(job.view.progress?.transferredBytes).toBe(6);
    info.mockResolvedValueOnce({...resume,status:"paused"});
    await job.start();
    expect(api.resumeTransferApi).toHaveBeenCalledTimes(1);
    expect(send.mock.calls.slice(3).map(args=>[args[0],args[1],args[5]])).toEqual([["batch-one",1,"two"]]);
    expect(job.view.phase).toBe("completed");
    expect(create).toHaveBeenCalledTimes(1);
  });

  it("reconciles a missing final response before sending any bytes again", async () => {
    const {job} = fixture();
    finish.mockRejectedValueOnce(new TypeError("Network error"));
    await job.start();
    expect(job.view.issue).toBe("confirm");
    info.mockResolvedValueOnce({...resume,status:"completed", transferredBytes:7});
    await job.start();
    expect(job.view.phase).toBe("completed");
    expect(send).toHaveBeenCalledTimes(3);
    expect(finish).toHaveBeenCalledTimes(1);
  });

  it("does not mix up a changed file list, duplicate IDs or missing checkpoints", async () => {
    const {job} = fixture();
    send.mockRejectedValueOnce(new api.HttpError(403,"Not approved"));
    await job.start();
    info.mockResolvedValueOnce({...resume, files:[resume.files[0],resume.files[0]]});
    await job.start();
    expect(job.view.issue).toBe("changed");
    info.mockRejectedValueOnce(new Error("offline"));
    await job.start();
    expect(job.view.issue).toBe("network");
    info.mockResolvedValueOnce({...resume,status:"cancelled"});
    await job.start();
    expect(job.view.issue).toBe("expired");
    expect(send).toHaveBeenCalledTimes(1);
    expect(create).toHaveBeenCalledTimes(1);
    expect(finish).not.toHaveBeenCalled();
  });

  it("waits for the ID when cancelled during creation and never starts uploading", async () => {
    const {job} = fixture();
    let accept!: (value: typeof transfer) => void;
    create.mockImplementationOnce(()=>new Promise(resolve=>{ accept=resolve; }));
    const start = job.start();
    const stop = job.cancel();
    accept(transfer);
    await Promise.all([start,stop]);
    expect(job.view.phase).toBe("cancelled");
    expect(api.cancelTransferApi).toHaveBeenCalledOnce();
    expect(send).not.toHaveBeenCalled();
    expect(finish).not.toHaveBeenCalled();
  });

  it("aborts the active request and reports an unconfirmed remote cancellation", async () => {
    const {job} = fixture();
    let ready!: () => void;
    const started = new Promise<void>(resolve=>{ ready=resolve; });
    send.mockImplementationOnce((...args)=>new Promise((_,reject)=>{
      args[6]?.addEventListener("abort",()=>reject(new Error("cancelled")));
      ready();
    }));
    vi.mocked(api.cancelTransferApi).mockRejectedValueOnce(new TypeError("Offline"));
    const run = job.start();
    await started;
    await job.cancel();
    await run;
    expect(job.view.issue).toBe("cancelFailed");
    await job.cancel();
    expect(job.view.phase).toBe("cancelled");
    expect(finish).not.toHaveBeenCalled();
  });

  it("re-checks the host after a lost chunk response rather than blindly posting twice", async () => {
    vi.useFakeTimers();
    try {
      const {job} = fixture();
      send.mockRejectedValueOnce(new TypeError("Lost acknowledgement"));
      vi.mocked(api.getCompletedChunks).mockResolvedValueOnce([0]);
      const run = job.start();
      await vi.advanceTimersByTimeAsync(900);
      await run;
      expect(job.view.phase).toBe("completed");
      expect(send.mock.calls.filter(args=>args[5]==="one")).toHaveLength(1);
    } finally { vi.useRealTimers(); }
  });

  it("pins relay and session identity and handles an all-empty batch", async () => {
    const {job} = fixture({...host,targetId:"phone-b",relay:true}, [new File([],"blank.txt")]);
    vi.mocked(api.createRelay).mockResolvedValueOnce({transferId:"relay-7",files:[
      {id:"blank",name:"blank.txt",chunkSize:3,totalChunks:0},
    ]});
    expect(job.ownsSession("session-B","phone")).toBe(false);
    expect(job.ownsSession("session-A","other")).toBe(false);
    await job.start();
    expect(job.view.phase).toBe("completed");
    expect(create).not.toHaveBeenCalled();
    expect(api.createRelay).toHaveBeenCalledOnce();
    expect(finish).toHaveBeenCalledOnce();
    expect(send).not.toHaveBeenCalled();
  });

  it("rejects invalid chunk positions and counts the last short chunk once", () => {
    expect(checkpointBytes([1,1],4,3).bytes).toBe(1);
    expect(()=>checkpointBytes([-1],4,3)).toThrow();
    expect(()=>checkpointBytes([0,2],4,3)).toThrow();
    expect(()=>checkpointBytes([1],4,0)).toThrow();
  });
});
