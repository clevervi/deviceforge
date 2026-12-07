import {
  Cable,
  RefreshCw,
  Server,
  Smartphone,
  Usb,
  Zap,
} from "lucide-react";
import { useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { DeviceCard } from "../components/devices/DeviceCard";
import { PhoneHelp } from "../components/devices/PhoneHelp";
import { Card } from "../components/ui/Card";
import { EmptyState } from "../components/ui/EmptyState";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { useDashboard } from "../hooks/useDashboard";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import { maskSerial } from "../services/format";

export function DevicesPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const { data, loading, refreshing, error, refresh } = useDashboard();
  const [startingAdb, setStartingAdb] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  const startAdb = async () => {
    setStartingAdb(true);
    setActionError(null);
    try {
      await api.startAdbServer();
      await refresh();
    } catch (caught) {
      setActionError(String(caught));
    } finally {
      setStartingAdb(false);
    }
  };

  if (loading && !data) {
    return (
      <div className="page-loading">
        <Spinner label={t("common.loading")} />
      </div>
    );
  }

  const usbDevices = data?.devices ?? [];
  const adbDevices = data?.adb_devices ?? [];

  return (
    <div className="page-stack">
      <PageHeader
        title={t("devices.title")}
        subtitle={t("devices.subtitle")}
        actions={
          <button
            type="button"
            className="btn btn-ghost"
            onClick={() => void refresh()}
            disabled={refreshing}
          >
            <RefreshCw size={16} className={refreshing ? "spin" : ""} />
            {t("devices.refresh")}
          </button>
        }
      />

      {error && <ErrorBanner message={error} />}
      {actionError && (
        <ErrorBanner message={actionError} onClose={() => setActionError(null)} />
      )}

      <Card
        title={t("devices.usb")}
        icon={<Usb size={18} />}
        subtitle={`${usbDevices.length} ${t("topbar.devices")}`}
      >
        {usbDevices.length === 0 ? (
          <EmptyState
            icon={<Cable size={28} />}
            title={t("devices.empty")}
            body={t("devices.emptyBody")}
            action={
              <button type="button" className="btn btn-primary" onClick={() => void refresh()}>
                <RefreshCw size={15} />
                {t("common.refresh")}
              </button>
            }
          />
        ) : (
          <div className="device-grid">
            {usbDevices.map((device) => (
              <DeviceCard
                key={device.id}
                device={device}
                onOpen={() => navigate(`/devices/${encodeURIComponent(device.id)}`)}
              />
            ))}
          </div>
        )}
      </Card>

      <Card
        title={t("devices.adb")}
        icon={<Server size={18} />}
        subtitle={`${adbDevices.length} ${t("topbar.devices")}`}
        actions={
          <button
            type="button"
            className="btn btn-ghost btn-small"
            onClick={() => void startAdb()}
            disabled={startingAdb}
          >
            {startingAdb ? <Spinner /> : <Zap size={14} />}
            {t("dashboard.startAdb")}
          </button>
        }
      >
        {adbDevices.length === 0 ? (
          <EmptyState
            icon={<Smartphone size={28} />}
            title={t("devices.adbEmpty")}
            body={t("devices.adbEmptyBody")}
          />
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>{t("devices.serial")}</th>
                  <th>{t("devices.state")}</th>
                  <th>{t("devices.model")}</th>
                  <th>{t("devices.product")}</th>
                  <th>{t("devices.transport")}</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {adbDevices.map((device) => (
                  <tr key={device.serial}>
                    <td className="mono">{maskSerial(device.serial)}</td>
                    <td>
                      <StatusPill
                        tone={
                          device.state === "device"
                            ? "success"
                            : device.state === "unauthorized"
                              ? "warning"
                              : "danger"
                        }
                      >
                        {device.state}
                      </StatusPill>
                    </td>
                    <td>{device.model ?? "—"}</td>
                    <td>{device.product ?? "—"}</td>
                    <td className="mono">{device.transport_id ?? "—"}</td>
                    <td className="align-right">
                      <Link
                        to={`/operations?adb=${encodeURIComponent(device.serial)}`}
                        className="btn btn-ghost btn-small"
                      >
                        {t("devices.operations")}
                      </Link>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      {usbDevices.length === 0 && <PhoneHelp />}
    </div>
  );
}
