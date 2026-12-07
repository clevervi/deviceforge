import { ChevronRight, Smartphone } from "lucide-react";
import { useI18n } from "../../i18n";
import type { DeviceSummary } from "../../services/types";
import { maskSerial, modeLabel } from "../../services/format";
import { ProtocolBadge } from "./ProtocolBadge";

interface DeviceCardProps {
  device: DeviceSummary;
  onOpen: () => void;
}

export function DeviceCard({ device, onOpen }: DeviceCardProps) {
  const { t } = useI18n();
  return (
    <button type="button" className="device-card" onClick={onOpen}>
      <div className="device-card-icon">
        <Smartphone size={22} />
      </div>
      <div className="device-card-main">
        <div className="device-card-title">
          <strong>{device.label}</strong>
          <ChevronRight size={16} />
        </div>
        <div className="device-card-meta">
          <span>
            {device.profile?.vendor_name ?? device.manufacturer ?? t("common.unknown")}
          </span>
          <span className="mono">
            {device.vendor_id.toString(16).padStart(4, "0")}:
            {device.product_id.toString(16).padStart(4, "0")}
          </span>
          <span>{device.location}</span>
        </div>
        <div className="device-card-badges">
          {device.modes.map((mode) => (
            <span key={mode} className="mode-badge">
              {modeLabel(mode)}
            </span>
          ))}
          {device.protocols.map((protocol) => (
            <ProtocolBadge key={protocol.protocol} protocol={protocol.protocol} />
          ))}
        </div>
        <div className="device-card-foot">
          <span>{t("devices.serial")}: {maskSerial(device.serial)}</span>
          <span>
            {device.interface_count}{" "}
            {device.interface_count === 1
              ? t("devices.interfaceSingular")
              : t("devices.interfaces").toLowerCase()}
          </span>
        </div>
      </div>
    </button>
  );
}
