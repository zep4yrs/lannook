import { inject, provide, shallowRef, type InjectionKey, type ShallowRef } from "vue";
import type { BatchView } from "@/services/uploadBatch";

export interface BrowserSend {
  id: string;
  view: BatchView;
  cancel: () => Promise<void>;
  resume: () => Promise<void>;
  canResume: boolean;
}
const key: InjectionKey<ShallowRef<BrowserSend | undefined>> = Symbol("current-browser-send");

export function provideBrowserSend() {
  provide(key, shallowRef<BrowserSend>());
}

export function useBrowserSend() {
  return inject(key, shallowRef<BrowserSend>());
}
