import {
  AlertTriangle,
  Database,
  Download,
  FileText,
  RefreshCw,
  Server,
  ShieldCheck,
  Usb,
  Wrench,
} from "lucide-react";
import { useEffect, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { Card } from "../components/ui/Card";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import type { SystemReport, ToolStatus } from "../services/types";

export function ReportsPage() {
  const { t } = useI18n();
  const [report, setReport] = useState<SystemReport | null>(null);
  const [tools, setTools] = useState<ToolStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);
  const [exportedPath, setExportedPath] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = async () => {
    setLoading(true);
    try {
      const [systemReport, toolStatus] = await Promise.all([
        api.getDoctor(),
        api.getTools(),
      ]);
      setReport(systemReport);
      setTools(toolStatus);
      setError(null);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const exportReport = async () => {
    const path = await save({
      defaultPath: "deviceforge-evidence.json",
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (!path) return;

    setExporting(true);
    setError(null);
    try {
      const written = await api.exportEvidence(path);
      setExportedPath(written);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setExporting(false);
    }
  };

  return (
    <div className="page-stack">
      <PageHeader
        title={t("reports.title")}
        subtitle={t("reports.subtitle")}
        actions={
          <div className="inline-actions">
            <button type="button" className="btn btn-ghost" onClick={() => void load()} disabled={loading}>
              <RefreshCw size={16} className={loading ? "spin" : ""} />
              {t("reports.reload")}
            </button>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => void exportReport()}
              disabled={exporting}
            >
              {exporting ? <Spinner /> : <Download size={16} />}
              {exporting ? t("reports.exporting") : t("reports.export")}
            </button>
          </div>
        }
      />

      {error && <ErrorBanner message={error} onClose={() => setError(null)} />}
      {exportedPath && (
        <div className="notice-banner">
          <ShieldCheck size={16} />
          {t("reports.exported")}: <span className="mono">{exportedPath}</span>
        </div>
      )}

      {loading && !report ? (
        <div className="page-loading">
          <Spinner label={t("common.loading")} />
        </div>
      ) : (
        <div className="stats-grid">
          <Card title={t("reports.usb")} icon={<Usb size={18} />}>
            <div className="stat-value">
              {report?.usb_devices ?? t("common.unavailable")}
            </div>
            {report?.usb_error ? (
              <StatusPill tone="danger">{report.usb_error}</StatusPill>
            ) : (
              <StatusPill tone="success">{t("common.ready")}</StatusPill>
            )}
          </Card>

          <Card title={t("reports.adb")} icon={<Server size={18} />}>
            <div className="stat-value">
              {report?.adb.version ? `v${report.adb.version}` : "—"}
            </div>
            <StatusPill tone={report?.adb.version ? "success" : "warning"}>
              {report?.adb.version ? t("dashboard.adbRunning") : t("dashboard.adbStopped")}
            </StatusPill>
          </Card>

          <Card title={t("reports.database")} icon={<Database size={18} />}>
            <div className="kv-grid">
              <div>
                <span className="kv-label">{t("dashboard.vendors")}</span>
                <strong>{report?.db.vendors ?? "—"}</strong>
              </div>
              <div>
                <span className="kv-label">{t("dashboard.profiles")}</span>
                <strong>{report?.db.profiles ?? "—"}</strong>
              </div>
              <div>
                <span className="kv-label">{t("dashboard.usbRules")}</span>
                <strong>{report?.db.usb_rules ?? "—"}</strong>
              </div>
              <div>
                <span className="kv-label">{t("common.error")}</span>
                <strong>{report?.db_errors ?? "—"}</strong>
              </div>
            </div>
          </Card>

          <Card title={t("reports.permissions")} icon={<ShieldCheck size={18} />}>
            <div className="stacked">
              <StatusPill tone={report?.config_writable ? "success" : "warning"}>
                {report?.config_writable
                  ? t("dashboard.configWritable")
                  : t("dashboard.configReadonly")}
              </StatusPill>
              <span className="mono break">{report?.config_dir ?? "—"}</span>
            </div>
          </Card>
        </div>
      )}

      <div className="dashboard-grid">
        <Card title={t("reports.environment")} icon={<FileText size={18} />}>
          {report ? (
            <div className="kv-grid detail-kv">
              <div>
                <span className="kv-label">DeviceForge</span>
                <strong>v{report.version}</strong>
              </div>
              <div>
                <span className="kv-label">OS</span>
                <strong>
                  {report.os} / {report.arch}
                </strong>
              </div>
              <div>
                <span className="kv-label">{t("reports.health")}</span>
                <strong>{report.db_errors === 0 ? t("common.ready") : "—"}</strong>
              </div>
            </div>
          ) : (
            <p className="muted">{t("common.unavailable")}</p>
          )}
        </Card>

        <Card title={t("reports.tools")} icon={<Wrench size={18} />}>
          {tools ? (
            <div className="stacked">
              <div className="tool-row">
                <Server size={16} />
                <span>ADB</span>
                <StatusPill tone={tools.adb_path ? "success" : "warning"}>
                  {tools.adb_version ?? tools.adb_path ?? t("common.unavailable")}
                </StatusPill>
              </div>
              {tools.error && (
                <div className="inline-warning">
                  <AlertTriangle size={15} />
                  {tools.error.startsWith("adb was not found")
                    ? t("reports.adbMissing")
                    : tools.error}
                </div>
              )}
            </div>
          ) : (
            <p className="muted">{t("reports.noTools")}</p>
          )}
        </Card>
      </div>

      <Card title={t("settings.privacy")} icon={<ShieldCheck size={18} />}>
        <p className="muted">{t("reports.privacy")}</p>
      </Card>
    </div>
  );
}
