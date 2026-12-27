import type { DeviceType, Platform } from "@/types";

export type DeviceProfile = { platform: Platform; deviceType: DeviceType };
type BrowserHints = {
  userAgent: string;
  maxTouchPoints?: number;
  platform?: string;
  userAgentData?: { platform?: string; mobile?: boolean };
};

// This is visual metadata, never a security decision or a routing key. In
// particular, resizing the browser window cannot turn a PC into a phone.
export function browserProfile(browser: BrowserHints): DeviceProfile {
  const ua = browser.userAgent;
  const os = browser.userAgentData?.platform || browser.platform || "";
  const mobile = browser.userAgentData?.mobile;
  const ipad = /iPad/i.test(ua) ||
    (/Macintosh|MacIntel|macOS/i.test(ua + " " + os) && (browser.maxTouchPoints ?? 0) > 1);
  if (ipad) return { platform: "ios", deviceType: "tablet" };
  if (/iPhone|iPod/i.test(ua)) return { platform: "ios", deviceType: "phone" };
  if (/Android/i.test(ua + " " + os)) {
    const phone = mobile ?? /Mobile/i.test(ua);
    return { platform: "android", deviceType: phone ? "phone" : "tablet" };
  }
  if (/Windows Phone/i.test(ua)) return { platform: "web", deviceType: "phone" };
  if (/Windows|Win32|Win64/i.test(ua + " " + os)) return { platform: "windows", deviceType: "desktop" };
  if (/Macintosh|MacIntel|macOS/i.test(ua + " " + os)) return { platform: "macos", deviceType: "desktop" };
  if (/CrOS|Chrome OS/i.test(ua + " " + os)) return { platform: "chromeos", deviceType: "desktop" };
  if (/Tablet/i.test(ua)) return { platform: "web", deviceType: "tablet" };
  if (mobile || /Mobile/i.test(ua)) return { platform: "web", deviceType: "phone" };
  if (/Linux|X11/i.test(ua + " " + os)) return { platform: "linux", deviceType: "desktop" };
  return { platform: "web", deviceType: "browser" };
}

export function browserName({ platform, deviceType }: DeviceProfile) {
  switch (platform) {
    case "ios": return deviceType === "tablet" ? "iPad" : "iPhone";
    case "windows": return "Windows";
    case "macos": return "Mac";
    case "linux": return "Linux";
    case "chromeos": return "ChromeOS";
    case "android": return "Android";
    default: return "Web";
  }
}

export function displayType(type?: string, platform?: string): DeviceType {
  if (type === "laptop" || type === "tablet" || type === "desktop") return type;
  if (/^(windows|macos|linux|chromeos)$/i.test(platform || "")) return "desktop";
  if (type === "phone") return "phone";
  return "browser";
}

// The host is a virtual endpoint with a reserved ID. A second PC using the
// browser is a peer, even when both sides are Windows desktops.
export function requiresRelay(targetId?: string | null): boolean {
  return !!targetId && targetId !== "desktop";
}
