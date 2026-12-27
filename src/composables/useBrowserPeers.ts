import { onUnmounted, shallowRef, watch } from "vue";
import { getAvailableDevices } from "@/services/api";
import { useDevicesStore } from "@/stores/devices";
import { useMobileSessionStore } from "@/stores/mobileSession";
import type { Device } from "@/types";

// The composer and the receipt view use one approved list. A response from
// a previous pairing must never populate the next browser session.
export function useBrowserPeers() {
  const devices = useDevicesStore();
  const session = useMobileSessionStore();
  const failed = shallowRef(false);
  let generation = 0;
  let pickedDefault = false;
  let pending = false;
  let timer = 0;
  async function refresh() {
    const token = session.sessionToken;
    if (document.hidden || pending || !token || !session.isApproved) return;
    const request = generation;
    pending = true;
    try {
      const result = await getAvailableDevices(token);
      if (request !== generation || token !== session.sessionToken || !session.isApproved) return;
      const peers = (Array.isArray(result.devices) ? result.devices : []) as Device[];
      devices.setDevices(peers);
      if (!pickedDefault) {
        pickedDefault = true;
        const host = peers.find(d => d.id === "desktop" && d.approved && d.online);
        if (host && !devices.selectedDeviceId) devices.selectDevice(host.id);
      }
      failed.value = false;
    } catch {
      if (request === generation) failed.value = true;
    } finally {
      if (request === generation) pending = false;
    }
  }
  watch(() => [session.sessionToken,session.isApproved,session.deviceId] as const, () => {
    generation++;
    pending = false;
    pickedDefault = false;
    failed.value = false;
    devices.setDevices([]);
    window.clearInterval(timer);
    if (!session.isApproved || !session.sessionToken) return;
    void refresh();
    timer = window.setInterval(refresh,5000);
  }, {immediate:true});
  document.addEventListener("visibilitychange", refresh);
  onUnmounted(() => {
    generation++;
    window.clearInterval(timer);
    document.removeEventListener("visibilitychange",refresh);
  });
  return {refresh,failed};
}
