import { computed, shallowRef, ref } from "vue";
import { defineStore } from "pinia";
import { isTauri } from "@/services/tauri";
import { emptySnapshot, peerAction, peerIssue, type PeerCommand, type PeerSnapshot } from "@/services/peer";

export const usePeerStore=defineStore("peer",()=>{
  const snapshot=shallowRef<PeerSnapshot>(emptySnapshot());
  const phase=computed(()=>snapshot.value.phase);
  const busy=ref("");
  const problem=ref("");
  const pending=computed(()=>snapshot.value.receipts.filter(r=>r.status==="offered" && r.incoming));
  const inSession=computed(()=>!["idle","ended"].includes(phase.value));
  const available=ref(false);
  let listening=false;
  let timer=0;
  let epoch=0;
  let latest=0;

  function schedule() {
    window.clearTimeout(timer);
    if (!listening || !inSession.value) return;
    const working=snapshot.value.receipts.some(row=>row.status==="sending" || row.status==="receiving");
    timer=window.setTimeout(refresh,working ? 350 : document.hidden ? 1650 : 840);
  }
  function update(next:PeerSnapshot) {
    if(next.generation<snapshot.value.generation) return;
    snapshot.value=next;
    available.value=true;
    schedule();
  }
  async function refresh(){
    if(!isTauri()) return;
    const ticket=++latest;
    try {
      const response=await peerAction(snapshot.value.generation,{kind:"status"});
      if(listening && ticket===latest) update(response);
    } catch(cause) {
      if(ticket===latest){
        if(inSession.value) problem.value=peerIssue(cause);
        available.value=false;
        schedule();
      }
    }
  }
  function start() {
    if(listening) return;
    listening=true;
    document.addEventListener("visibilitychange",refresh);
    void refresh();
  }
  function stop() {
    listening=false;latest++;
    window.clearTimeout(timer);
    document.removeEventListener("visibilitychange",refresh);
  }
  async function perform(action:PeerCommand):Promise<boolean> {
    // Stopping a session always wins, including during a slow network request.
    if(busy.value && action.kind!=="disconnect")return false;
    const ticket=++epoch;
    const generation=snapshot.value.generation;
    busy.value=action.kind;
    problem.value="";
    latest++;
    try {
      const result=await peerAction(generation,action);
      if(ticket!==epoch)return false;
      latest++;
      update(result);
      return true;
    } catch(cause) {
      if(ticket===epoch){
        problem.value=peerIssue(cause);
        await refresh();
      }
      return false;
    } finally {
      if(ticket===epoch)busy.value="";
    }
  }
  return {snapshot,phase,busy,problem,pending,available,inSession,start,stop,refresh,perform};
});
