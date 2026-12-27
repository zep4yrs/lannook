import { onBeforeUnmount, watch } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "@/stores/app";
import { useTransfersStore } from "@/stores/transfers";
import { useDevicesStore } from "@/stores/devices";
import { useLocale } from "@/i18n";
import { changedActivities, transferActivities, type Activity } from "@/utils/activity";

export function useActivityNotices() {
  const app = useAppStore();
  const devices = useDevicesStore();
  const transfers = useTransfersStore();
  const router = useRouter();
  const { t } = useLocale();
  const disconnects = new Map<string,number>();

  function viewDevice(id: string) {
    void router.push({name:"devices",query:{device:id}});
  }
  watch(() => devices.pendingApprovals.map(item => ({id:item.id,name:item.name})), (items, former) => {
    const first = items[0];
    if (!first) {
      app.dismissNotice("requests");
      return;
    }
    if (first.id === former?.[0]?.id && items.length === former.length) return;
    app.pushToast("info", t("notice.request",{name:first.name}),
      items.length > 1 ? t("notice.more",{count:items.length - 1}) : undefined, {
        key:"requests",duration:8500,
        action: {label:t("notice.open"),run:() => viewDevice(first.id)},
      });
  },{immediate:true});

  watch(() => devices.hasLoaded ?
    new Map(devices.devices.map(d => [d.id,{name:d.name,online:d.online,approved:d.approved}])) : undefined,
    (next, before) => {
      if (!next || !before) return;
      for (const [id,d] of next) {
        const previous = before.get(id);
        const key = "device:" + id;
        const pending = disconnects.get(id);
        if (d.online && d.approved) {
          if (pending !== undefined) {
            clearTimeout(pending);
            disconnects.delete(id);
          } else if (!previous?.online || !previous.approved) {
            app.pushToast("success", t("notice.connected",{name:d.name}), undefined, {
              key, duration:3500, action:{label:t("join.next"),run:() => viewDevice(id)},
            });
          }
        } else if (previous?.online && previous.approved && !d.online && pending === undefined) {
          // A browser that reloads often opens its replacement socket within a few hundred ms.
          disconnects.set(id,window.setTimeout(() => {
            disconnects.delete(id);
            const peer = devices.devices.find(item => item.id === id);
            if (peer && !peer.online && app.serverRunning) {
              app.pushToast("info",t("notice.disconnected",{name:d.name}),undefined,{
                key,duration:4000,action:{label:t("join.next"),run:() => viewDevice(id)},
              });
            }
          },850));
        } else if (!d.approved) {
          app.dismissNotice(key);
        }
      }
      for (const id of before.keys()) if (!next.has(id)) {
        clearTimeout(disconnects.get(id));
        disconnects.delete(id);
        app.dismissNotice("device:" + id);
      }
    }, {immediate:true});

  function announce(item: Activity) {
    const {phase,key,task,dispatchId,count,filename,total,done} = item;
    if (phase === "cancelled") { app.dismissNotice(key); return; }
    const complete = phase === "completed";
    const attention = phase === "incomplete" || phase === "rejected" || phase === "paused";
    const title = phase === "paused" ? t("notice.paused")
      : phase === "rejected" ? t("notice.rejected")
      : phase === "incomplete" ? (dispatchId ? t("notice.checkGroup",{done,total}) : t("notice.failed"))
      : complete ? (dispatchId ? t("notice.completeGroup",{count:total}) : t("notice.complete",{count}))
      : dispatchId ? t("notice.startGroup",{count:total})
      : phase === "waiting" ? t("notice.pending") : t("notice.started",{count});
    app.pushToast(complete ? "success" : attention ? "warning" : "info",title,filename,{
      key, action:{
        label:t(complete ? "notice.list" : attention ? "notice.browse" : "notice.progress"),
        run:() => {
          if (dispatchId && !complete) {
            void router.push({name:"home",query:{dispatch:dispatchId}});
          } else {
            void router.push({name:"transfers",query:{task,...(complete ? {filter:"completed"} : {})}});
          }
        },
      },
    });
  }
  watch(() => transfers.hasLoaded ? transferActivities(transfers.transfers) : undefined,
    (next,before) => {
      if (!next || !before) return;
      for (const key of before.keys()) if (!next.has(key)) app.dismissNotice(key);
      for (const item of changedActivities(before,next)) announce(item);
    },{immediate:true});
  onBeforeUnmount(() => {
    for (const timer of disconnects.values()) clearTimeout(timer);
    disconnects.clear();
  });
}
