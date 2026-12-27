import { describe, expect, it } from "vitest";
import { browserProfile, browserName, displayType, requiresRelay } from "./deviceProfile";

describe("device metadata and transfer endpoints", () => {
  it.each([
    ["Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 0, "windows", "desktop", "Windows"],
    ["Windows NT 10.0; Win64; x64", 10, "windows", "desktop", "Windows"],
    ["Macintosh; Intel Mac OS X 10_15_7", 0, "macos", "desktop", "Mac"],
    ["X11; Linux x86_64", 0, "linux", "desktop", "Linux"],
    ["X11; CrOS x86_64", 0, "chromeos", "desktop", "ChromeOS"],
    ["Macintosh; Intel Mac OS X 10_15_7", 5, "ios", "tablet", "iPad"],
    ["iPad; CPU OS 16_0 like Mac OS X", 5, "ios", "tablet", "iPad"],
    ["iPhone; CPU iPhone OS 15_0 like Mac OS X", 5, "ios", "phone", "iPhone"],
    ["Linux; Android 15; K Chrome/142 Mobile Safari", 5, "android", "phone", "Android"],
    ["Linux; Android 14; K Chrome/142 Safari", 5, "android", "tablet", "Android"],
    ["Unknown", 0, "web", "browser", "Web"],
  ])("classifies %s with %i touch points", (userAgent, maxTouchPoints, platform, deviceType, name) => {
    const profile=browserProfile({userAgent, maxTouchPoints});
    expect(profile).toEqual({ platform, deviceType });
    expect(browserName(profile)).toBe(name);
  });
  it("respects modern platform hints and existing explicit device shapes", () => {
    expect(browserProfile({userAgent:"",userAgentData:{platform:"Android", mobile:true}}).deviceType).toBe("phone");
    expect(displayType("phone","windows")).toBe("desktop");
    expect(displayType("laptop","windows")).toBe("laptop");
    expect(displayType()).toBe("browser");
  });
  it("relays to every peer including the second PC, never to the host itself", () => {
    expect(requiresRelay("desktop")).toBe(false);
    expect(requiresRelay("another-pc")).toBe(true);
    expect(requiresRelay("tablet-a")).toBe(true);
    expect(requiresRelay(null)).toBe(false);
  });
});
