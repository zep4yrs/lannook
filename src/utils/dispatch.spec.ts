import { describe, expect, it } from "vitest";
import type { TransferTask } from "@/types";
import { activeMembers, dispatchRetryable, dispatchStats, DownloadMeter } from "./dispatch";
import { displayStatus, isActiveTask, isOutgoingInvitation } from "./transferState";

function request(patch: Partial<TransferTask> = {}): TransferTask {
  return {
    id:"first", dispatchId:"set", dispatchAttempt:0, direction:"download_from_host",
    sourceDeviceId:"local", targetDeviceId:"one", status:"pending",
    totalBytes:10, transferredBytes:0, progress:0, speedBytesPerSecond:0,
    files:[{id:"a",name:"same.txt",size:6},{id:"b",name:"same.txt",size:4}],
    createdAt:"2026-09-01T00:00:00Z", ...patch,
  };
}

describe("desktop distribution",()=>{
  it("keeps separate recipients and only their latest attempt, irrespective of SQLite time ties",()=>{
    const first=request({status:"cancelled"});
    const replaced=request({id:"new",dispatchAttempt:1});
    const other=request({id:"other",targetDeviceId:"two",status:"completed"});
    for (const list of [[first,replaced,other],[other,replaced,first]]) {
      const members=activeMembers([...list,request({dispatchId:"different"})],"set");
      expect(members.map(item=>item.id)).toEqual(["new","other"]);
      expect(dispatchStats(members)).toEqual({ done:1, sent:10,total:20,progress:.5 });
    }
  });
  it("does not resend to a recipient who declined, succeeded, or has an active invitation",()=>{
    for(const status of ["pending","completed","rejected","accepted","paused"] as const) {
      expect(dispatchRetryable(request({status}))).toBe(false);
    }
    expect(dispatchRetryable(request({status:"cancelled"}))).toBe(true);
    expect(dispatchRetryable(request({status:"failed",dispatchId:null}))).toBe(false);
  });
  it("distinguishes awaiting consent from accepted and local uploads",()=>{
    expect(displayStatus(request())).toBe("awaiting_acceptance");
    expect(isOutgoingInvitation(request())).toBe(true);
    expect(isActiveTask(request({acceptedAt:"2026-09-02"}))).toBe(true);
    expect(isOutgoingInvitation(request({acceptedAt:"2026-09-02"}))).toBe(false);
    expect(isOutgoingInvitation(request({direction:"upload_to_host"}))).toBe(false);
  });
  it("uses delivery count for an all-empty selection",()=>{
    expect(dispatchStats([request({totalBytes:0,status:"completed"}),request({totalBytes:0})]).progress).toBe(.5);
    expect(dispatchStats([]).progress).toBe(0);
  });
  it("combines per-file progress without jumping to 100% at the first file",()=>{
    const meter=new DownloadMeter();
    const task=request();
    const sample=(fileId:string,transferredBytes:number,at=0)=>meter.update(task,{
      transferId:task.id,fileId,transferredBytes,speedBytesPerSecond:2,
    },at);
    expect(sample("b",2)?.progress).toBe(.2);
    expect(sample("a",1)?.speedBytesPerSecond).toBe(4);
    expect(sample("a",6)?.progress).toBe(.8);
    expect(sample("a",4,2300)?.speedBytesPerSecond).toBe(0);
    expect(sample("b",1)?.transferredBytes).toBe(8);
    expect(sample("b",8)?.transferredBytes).toBe(10);
    expect(sample("missing",8)).toBeNull();
    task.status="cancelled";
    expect(sample("a",6)).toBeNull();
  });
  it("isolates devices and ignores samples after a final receipt",()=>{
    const meter=new DownloadMeter();
    const event={transferId:"first",fileId:"b",transferredBytes:2,speedBytesPerSecond:1};
    expect(meter.update(request({id:"sibling"}),event)).toBeNull();
    expect(meter.update(request({status:"completed"}),event)).toBeNull();
    expect(meter.update(request({status:"paused"}),event)).toBeNull();
  });
});