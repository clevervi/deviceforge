export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "—";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KiB", "MiB", "GiB", "TiB"];
  let value = bytes;
  let unit = -1;
  do {
    value /= 1024;
    unit += 1;
  } while (value >= 1024 && unit < units.length - 1);
  return `${value >= 100 ? value.toFixed(0) : value.toFixed(1)} ${units[unit]}`;
}

export function maskSerial(serial: string | null | undefined): string {
  if (!serial) return "—";
  if (serial.length <= 4) return "••••";
  return `•••• ${serial.slice(-4)}`;
}

export function formatDate(unix: number | null | undefined): string {
  if (!unix) return "—";
  return new Date(unix * 1000).toLocaleString();
}

export function formatElapsed(start: number | null, end: number | null): string {
  if (!start) return "—";
  const seconds = Math.max(0, (end ?? Math.floor(Date.now() / 1000)) - start);
  if (seconds < 60) return `${seconds}s`;
  const minutes = Math.floor(seconds / 60);
  return `${minutes}m ${seconds % 60}s`;
}

export function hex(value: number, width = 2): string {
  return `0x${value.toString(16).padStart(width, "0")}`;
}

export function modeLabel(mode: string): string {
  const labels: Record<string, string> = {
    adb: "ADB",
    fastboot: "Fastboot",
    download: "Download",
    edl: "EDL",
    brom: "BROM",
    preloader: "Preloader",
    dfu: "DFU",
    recovery: "Recovery",
    mtp: "MTP",
    diagnostic: "Diagnostic",
    unknown: "Unknown",
  };
  return labels[mode] ?? mode;
}

export function chipsetLabel(chipset: string | null | undefined): string {
  if (!chipset) return "—";
  const labels: Record<string, string> = {
    mediatek: "MediaTek",
    qualcomm: "Qualcomm",
    exynos: "Exynos",
    tensor: "Tensor",
    kirin: "Kirin",
    apple: "Apple",
    unisoc: "Unisoc",
    rockchip: "Rockchip",
    other: "Other",
  };
  return labels[chipset] ?? chipset;
}

export function platformLabel(platform: string | null | undefined): string {
  if (!platform) return "—";
  const labels: Record<string, string> = {
    android: "Android",
    apple: "Apple",
    other: "Other",
  };
  return labels[platform] ?? platform;
}
