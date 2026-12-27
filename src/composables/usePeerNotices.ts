import { onBeforeUnmount, onMounted, watch } from "vue";
import { useRouter } from "vue-router";
import { useLocale } from "@/i18n";
import { useAppStore } from "@/stores/app";
import { usePeerStore } from "@/stores/peer";
import type { Tool } from "@/services/peer";

export function usePeerNotices() {
  const peer=usePeerStore();
  const app=useAppStore();
  const router=useRouter();
  const {t}=useLocale();
  onMounted(peer.start);
  onBeforeUnmount(peer.stop);
  function note(title:string,key:string,tool:Tool="direct",success=false,job?:string) {
    app.pushToast(success?"success":"info",title,undefined,{
      key:"peer."+key,duration:6500,
      action:{label:t(job?"peer.see":"peer.go"),run:()=>{void router.push({name:"peer",query:{tool,job}});}},
    });
  }
  let initialized=false;
  watch(()=>peer.snapshot,(next,old)=>{
    // Rebuilding a view is not a transfer event. Never replay completed history.
    if(!initialized){
      initialized=true;
      if(next.phase!=="review")return;
    }
    const here=router.currentRoute.value.name==="peer";
    if(next.phase!==old.phase){
      app.dismissNotice("peer.review");
      app.dismissNotice("peer.connection");
      if(next.phase==="review" && !here)note(t("peer.noticeVerify",{name:next.partner}),"review");
      if(next.phase==="ready")note(t("peer.noticeReady",{name:next.partner}),"connection","direct",true);
      if(next.phase==="ended" && old.phase==="ready")note(t("peer.noticeEnd",{name:old.partner}),"connection");
    }
    if(next.phase!=="ready") {
      app.dismissNotice("peer.share");app.dismissNotice("peer.clipboard");
      for(const row of old.receipts)app.dismissNotice("peer."+row.id);
      return;
    }
    if(next.remote.shareId && old.phase==="ready" && next.remote.shareId!==old.remote.shareId && (!here || router.currentRoute.value.query.tool!=="drive")){
      note(t("peer.noticeShare",{name:next.remote.folder||""}),"share","drive",true);
    }
    if(!next.remote.shareId)app.dismissNotice("peer.share");
    const former=new Map(old.receipts.map(row=>[row.id,row]));
    for(const row of next.receipts){
      const previous=former.get(row.id);
      if(previous?.status===row.status && previous?.message===row.message)continue;
      const name=row.files[0]?.name||next.partner;
      const key=row.id;
      const params={name,count:row.files.length};
      app.dismissNotice("peer."+key);
      if(row.status==="offered" && row.incoming)note(t("peer.noticeFiles",params),key,row.via,false,key);
      if(row.status==="completed"){
        if(next.watchSupported && row.incoming && row.via==="clipboard" && row.message!=="clipboardReady" && !previous?.message && next.local.clipboard && next.remote.clipboard && !next.clipboardWarning)continue;
        note(t(row.message==="clipboardReady"?"peer.noticePaste":row.incoming?"peer.noticeSaved":"peer.noticeSent",params),key,row.via,true,key);
      }
      if(row.status==="failed")note(t("peer.noticeFailed",params),key,row.via,false,key);
    }
    if(next.clipboardWarning && next.clipboardWarning!==old.clipboardWarning && !here){
      note(t("peer.clipAttention"),"clipboard","clipboard");
    }
  });
  return peer;
}
