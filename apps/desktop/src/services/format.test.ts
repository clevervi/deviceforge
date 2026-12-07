import { describe, expect, it } from "vitest";
import {
  chipsetLabel,
  formatBytes,
  formatElapsed,
  maskSerial,
  modeLabel,
  platformLabel,
} from "./format";

describe("formatBytes", () => {
  it("uses binary units", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024)).toBe("1.0 KiB");
    expect(formatBytes(1024 * 1024)).toBe("1.0 MiB");
  });
});

describe("maskSerial", () => {
  it("never renders a full serial", () => {
    expect(maskSerial("R58M123ABC")).toBe("•••• 3ABC");
    expect(maskSerial(null)).toBe("—");
    expect(maskSerial("AB")).toBe("••••");
  });
});

describe("formatElapsed", () => {
  it("formats seconds and minutes", () => {
    expect(formatElapsed(100, 125)).toBe("25s");
    expect(formatElapsed(100, 230)).toBe("2m 10s");
  });
});

describe("device labels", () => {
  it("maps serialized enum values to display labels", () => {
    expect(chipsetLabel("mediatek")).toBe("MediaTek");
    expect(chipsetLabel("other")).toBe("Other");
    expect(chipsetLabel(null)).toBe("—");
    expect(platformLabel("android")).toBe("Android");
    expect(platformLabel("apple")).toBe("Apple");
    expect(platformLabel(null)).toBe("—");
    expect(modeLabel("mtp")).toBe("MTP");
  });
});
