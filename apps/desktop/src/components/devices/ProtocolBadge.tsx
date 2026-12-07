const LABELS: Record<string, string> = {
  adb: "ADB",
  fastboot: "Fastboot",
  "mtk-brom": "MTK BROM",
  "qualcomm-edl": "Qualcomm EDL",
  "samsung-odin": "Samsung Download",
  "apple-recovery": "Apple DFU",
};

export function ProtocolBadge({ protocol }: { protocol: string }) {
  return (
    <span className={`protocol-badge protocol-${protocol.replace(/[^a-z0-9-]/g, "-")}`}>
      {LABELS[protocol] ?? protocol}
    </span>
  );
}
