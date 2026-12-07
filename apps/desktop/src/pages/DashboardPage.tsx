import {
  Activity,
  Cpu,
  Database,
  FileText,
  HardDrive,
  RefreshCw,
  Server,
  ShieldCheck,
  Smartphone,
  Usb,
  Wrench,
  Zap,
} from "lucide-react";
import { useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { useDashboard } from "../hooks/useDashboard";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import { formatDate, maskSerial } from "../services/format";
import { useJobsStore } from "../stores/jobsStore";
import { DeviceCard } from "../components/devices/DeviceCard";
import { ProtocolBadge } from "../components/devices/ProtocolBadge";
import { Card } from "../components/ui/Card";
import { EmptyState } from "../components/ui/EmptyState";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";

export function DashboardPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const { data, loading, refreshing, error, refresh } = useDashboard();
  const jobs = useJobsStore((state) => state.jobs);
  const [startingAdb, setStartingAdb] = useState(false);
  const [actionMessage, setActionMessage] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);

  const startAdb = async () => {
    setStartingAdb(true);
    setActionError(null);
    try {
      const output = await api.startAdbServer();
      setActionMessage(output || t("dashboard.adbRunning"));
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

  const system = data?.system;
  const devices = data?.devices ?? [];
  const protocols = data?.protocols ?? [];
  const usbCount = system?.usb_devices;
  const adbReady = Boolean(system?.adb.version);
  const activeJobs = jobs.filter(
    (job) => job.status === "running" || job.status === "queued",
  );

  return (
    <div className="page-stack">
      <PageHeader
        title={t("dashboard.title")}
        subtitle={t("dashboard.subtitle")}
        eyebrow="DEVICEFORGE / LOCAL"
        actions={
          <button
            type="button"
            className="btn btn-ghost"
            onClick={() => void refresh()}
            disabled={refreshing}
          >
            <RefreshCw size={16} className={refreshing ? "spin" : ""} />
            {t("common.refresh")}
          </button>
        }
      />

      {error && <ErrorBanner message={error} onClose={() => undefined} />}
      {actionError && (
        <ErrorBanner message={actionError} onClose={() => setActionError(null)} />
      )}
      {actionMessage && (
        <div className="notice-banner">
          <ShieldCheck size={16} />
          {actionMessage}
        </div>
      )}

      <div className="stats-grid">
        <Card
          className="stat-card"
          icon={<Usb size={18} />}
          title={t("dashboard.usb")}
          subtitle={t("dashboard.usbBody")}
        >
          <div className="stat-value">
            {usbCount ?? t("common.unavailable")}
            {usbCount !== null && usbCount !== undefined && (
              <span className="stat-unit">{t("topbar.devices")}</span>
            )}
          </div>
          {system?.usb_error ? (
            <StatusPill tone="danger">{system.usb_error}</StatusPill>
          ) : (
            <StatusPill
              tone={
                usbCount === null || usbCount === undefined ? "warning" : "success"
              }
            >
              {usbCount === null || usbCount === undefined
                ? t("common.unavailable")
                : t("common.ready")}
            </StatusPill>
          )}
        </Card>

        <Card
          className="stat-card"
          icon={<Server size={18} />}
          title={t("dashboard.adb")}
          subtitle={t("dashboard.adbBody")}
        >
          <div className="stat-value">
            {system?.adb.version ? `v${system.adb.version}` : "—"}
          </div>
          <div className="inline-actions">
            <StatusPill tone={adbReady ? "success" : "warning"}>
              {adbReady ? t("dashboard.adbRunning") : t("dashboard.adbStopped")}
            </StatusPill>
            {!adbReady && (
              <button
                type="button"
                className="btn btn-small btn-ghost"
                onClick={() => void startAdb()}
                disabled={startingAdb}
              >
                {startingAdb ? <Spinner /> : <Zap size={14} />}
                {t("dashboard.startAdb")}
              </button>
            )}
          </div>
        </Card>

        <Card
          className="stat-card"
          icon={<Smartphone size={18} />}
          title={t("dashboard.devices")}
          subtitle={t("dashboard.devicesBody")}
        >
          <div className="stat-value">{devices.length}</div>
          <StatusPill tone={devices.length ? "success" : "neutral"}>
            {devices.length ? t("common.ready") : t("dashboard.noDevices")}
          </StatusPill>
        </Card>

        <Card
          className="stat-card"
          icon={<Cpu size={18} />}
          title={t("dashboard.protocols")}
          subtitle={t("dashboard.protocolsBody")}
        >
          <div className="stat-value">{protocols.length}</div>
          <div className="stacked-badges">
            {protocols.map((protocol) => (
              <ProtocolBadge key={protocol.id} protocol={protocol.id} />
            ))}
          </div>
        </Card>
      </div>

      <div className="dashboard-grid">
        <Card
          title={t("devices.usb")}
          subtitle={t("devices.subtitle")}
          icon={<Smartphone size={18} />}
          actions={
            <Link to="/devices" className="btn btn-ghost btn-small">
              {t("dashboard.viewAll")}
            </Link>
          }
        >
          {devices.length === 0 ? (
            <EmptyState
              icon={<Usb size={28} />}
              title={t("dashboard.noDevices")}
              body={t("dashboard.noDevicesBody")}
              action={
                <div className="inline-actions">
                  <button type="button" className="btn btn-primary" onClick={() => void refresh()}>
                    <RefreshCw size={15} />
                    {t("dashboard.scan")}
                  </button>
                  <Link to="/devices" className="btn btn-ghost">
                    {t("help.needHelp")}
                  </Link>
                </div>
              }
            />
          ) : (
            <div className="device-list">
              {devices.slice(0, 4).map((device) => (
                <DeviceCard
                  key={device.id}
                  device={device}
                  onOpen={() => navigate(`/devices/${encodeURIComponent(device.id)}`)}
                />
              ))}
            </div>
          )}
        </Card>

        <div className="side-stack">
          <Card
            title={t("dashboard.recent")}
            subtitle={t("activity.subtitle")}
            icon={<Activity size={18} />}
            actions={
              <Link to="/activity" className="btn btn-ghost btn-small">
                {t("dashboard.viewAll")}
              </Link>
            }
          >
            {jobs.length === 0 ? (
              <p className="muted">{t("dashboard.noRecent")}</p>
            ) : (
              <div className="recent-jobs">
                {jobs.slice(0, 5).map((job) => (
                  <Link to="/activity" key={job.id} className="recent-job">
                    <span className={`job-dot job-dot-${job.status}`} />
                    <span className="recent-job-title">{job.title}</span>
                    <span className="muted">{formatDate(job.created_at)}</span>
                  </Link>
                ))}
              </div>
            )}
          </Card>

          <Card
            title={t("dashboard.quick")}
            icon={<Wrench size={18} />}
          >
            <div className="quick-actions">
              <Link to="/devices" className="quick-action">
                <Smartphone size={18} />
                <span>{t("dashboard.devices")}</span>
              </Link>
              <Link to="/firmware" className="quick-action">
                <HardDrive size={18} />
                <span>{t("dashboard.inspect")}</span>
              </Link>
              <Link to="/reports" className="quick-action">
                <FileText size={18} />
                <span>{t("dashboard.report")}</span>
              </Link>
            </div>
          </Card>
        </div>
      </div>

      <div className="dashboard-grid bottom">
        <Card
          title={t("dashboard.db")}
          icon={<Database size={18} />}
        >
          <div className="kv-grid">
            <div>
              <span className="kv-label">{t("dashboard.vendors")}</span>
              <strong>{system?.db.vendors ?? "—"}</strong>
            </div>
            <div>
              <span className="kv-label">{t("dashboard.profiles")}</span>
              <strong>{system?.db.profiles ?? "—"}</strong>
            </div>
            <div>
              <span className="kv-label">{t("dashboard.usbRules")}</span>
              <strong>{system?.db.usb_rules ?? "—"}</strong>
            </div>
            <div>
              <span className="kv-label">{t("common.error")}</span>
              <strong>{system?.db_errors ?? "—"}</strong>
            </div>
          </div>
        </Card>

        <Card title={t("dashboard.config")} icon={<ShieldCheck size={18} />}>
          <div className="config-row">
            <span>{system?.config_dir ?? "—"}</span>
            <StatusPill tone={system?.config_writable ? "success" : "warning"}>
              {system?.config_writable
                ? t("dashboard.configWritable")
                : t("dashboard.configReadonly")}
            </StatusPill>
          </div>
          <div className="config-row">
            <span>{t("devices.adb")}</span>
            <span className="muted">
              {data?.adb_devices.length ?? 0} {t("topbar.devices")}
            </span>
          </div>
          {data?.adb_devices.slice(0, 3).map((device) => (
            <div className="config-row" key={device.serial}>
              <span>{device.model ?? device.product ?? maskSerial(device.serial)}</span>
              <span className="mono">{maskSerial(device.serial)}</span>
            </div>
          ))}
        </Card>

        <Card title={t("dashboard.tools")} icon={<Wrench size={18} />}>
          <div className="tool-row">
            <Server size={16} />
            <span>ADB</span>
            <StatusPill tone={adbReady ? "success" : "warning"}>
              {system?.adb.version ? `v${system.adb.version}` : t("common.unavailable")}
            </StatusPill>
          </div>
          {activeJobs.length > 0 && (
            <div className="tool-row">
              <Activity size={16} />
              <span>{t("jobs.running")}</span>
              <span className="mono">{activeJobs.length}</span>
            </div>
          )}
          <p className="muted small">
            {t("dashboard.toolsBody")} <Link to="/settings">{t("nav.settings")}</Link>
          </p>
        </Card>
      </div>
    </div>
  );
}
