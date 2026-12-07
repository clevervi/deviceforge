import {
  AlertTriangle,
  CheckCircle2,
  Moon,
  RefreshCw,
  Server,
  Settings,
  ShieldCheck,
  Sun,
  Usb,
  Wrench,
  Zap,
} from "lucide-react";
import { useEffect, useState } from "react";
import { Card } from "../components/ui/Card";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import type { RawUsbDevice, SystemReport, ToolStatus } from "../services/types";
import { useAppStore } from "../stores/appStore";

export function SettingsPage() {
  const { t } = useI18n();
  const theme = useAppStore((state) => state.theme);
  const setTheme = useAppStore((state) => state.setTheme);
  const language = useAppStore((state) => state.language);
  const setLanguage = useAppStore((state) => state.setLanguage);
  const showAllUsb = useAppStore((state) => state.showAllUsb);
  const setShowAllUsb = useAppStore((state) => state.setShowAllUsb);
  const [tools, setTools] = useState<ToolStatus | null>(null);
  const [report, setReport] = useState<SystemReport | null>(null);
  const [rawDevices, setRawDevices] = useState<RawUsbDevice[]>([]);
  const [rawLoading, setRawLoading] = useState(false);
  const [rawError, setRawError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [startingAdb, setStartingAdb] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  const loadRaw = async () => {
    setRawLoading(true);
    setRawError(null);
    try {
      setRawDevices(await api.scanAllUsb());
    } catch (caught) {
      setRawError(String(caught));
    } finally {
      setRawLoading(false);
    }
  };

  useEffect(() => {
    if (showAllUsb) void loadRaw();
  }, [showAllUsb]);

  const load = async () => {
    setLoading(true);
    try {
      const [toolStatus, systemReport] = await Promise.all([
        api.getTools(),
        api.getDoctor(),
      ]);
      setTools(toolStatus);
      setReport(systemReport);
    } catch (caught) {
      setMessage(String(caught));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  const startAdb = async () => {
    setStartingAdb(true);
    setMessage(null);
    try {
      const output = await api.startAdbServer();
      setMessage(output || t("settings.adbStarted"));
      await load();
    } catch (caught) {
      setMessage(String(caught));
    } finally {
      setStartingAdb(false);
    }
  };

  return (
    <div className="page-stack">
      <PageHeader title={t("settings.title")} subtitle={t("settings.subtitle")} />

      <div className="settings-grid">
        <Card title={t("settings.appearance")} icon={<Settings size={18} />}>
          <div className="settings-row">
            <span>{t("settings.theme")}</span>
            <div className="segmented compact">
              <button
                type="button"
                className={theme === "dark" ? "segment-active" : ""}
                onClick={() => setTheme("dark")}
              >
                <Moon size={14} /> {t("settings.dark")}
              </button>
              <button
                type="button"
                className={theme === "light" ? "segment-active" : ""}
                onClick={() => setTheme("light")}
              >
                <Sun size={14} /> {t("settings.light")}
              </button>
            </div>
          </div>
        </Card>

        <Card title={t("settings.language")} icon={<Settings size={18} />}>
          <div className="settings-row">
            <span>{t("settings.language")}</span>
            <div className="segmented compact">
              <button
                type="button"
                className={language === "es" ? "segment-active" : ""}
                onClick={() => setLanguage("es")}
              >
                {t("settings.spanish")}
              </button>
              <button
                type="button"
                className={language === "en" ? "segment-active" : ""}
                onClick={() => setLanguage("en")}
              >
                {t("settings.english")}
              </button>
            </div>
          </div>
        </Card>

        <Card title={t("settings.adb")} icon={<Server size={18} />}>
          <div className="stacked">
            <div className="settings-row">
              <span>{t("settings.adbStatus")}</span>
              <StatusPill tone={report?.adb.version ? "success" : "warning"}>
                {report?.adb.version
                  ? `${t("dashboard.adbRunning")} · v${report.adb.version}`
                  : t("dashboard.adbStopped")}
              </StatusPill>
            </div>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => void startAdb()}
              disabled={startingAdb || (tools !== null && tools.adb_path === null)}
            >
              {startingAdb ? <Spinner /> : <Zap size={16} />}
              {t("settings.startAdb")}
            </button>
            {message && <p className="muted break">{message}</p>}
          </div>
        </Card>

        <Card
          title={t("settings.tools")}
          icon={<Wrench size={18} />}
          actions={
            <button
              type="button"
              className="btn btn-ghost btn-small"
              onClick={() => void load()}
              disabled={loading}
            >
              <RefreshCw size={14} className={loading ? "spin" : ""} />
              {t("settings.refreshTools")}
            </button>
          }
        >
          {tools ? (
            <div className="stacked">
              <div className="settings-row">
                <span>{t("settings.adbPath")}</span>
                <span className="mono break">{tools.adb_path ?? "—"}</span>
              </div>
              <div className="settings-row">
                <span>{t("settings.adbVersion")}</span>
                <span>{tools.adb_version ?? "—"}</span>
              </div>
              {tools.error && (
                <p className="inline-warning">
                  {tools.error.startsWith("adb was not found")
                    ? t("reports.adbMissing")
                    : tools.error}
                </p>
              )}
            </div>
          ) : (
            <p className="muted">{t("reports.noTools")}</p>
          )}
        </Card>

        <Card
          className="span-2"
          title={t("settings.usbDiagnostics")}
          icon={<Usb size={18} />}
          actions={
            showAllUsb ? (
              <button
                type="button"
                className="btn btn-ghost btn-small"
                onClick={() => void loadRaw()}
                disabled={rawLoading}
              >
                <RefreshCw size={14} className={rawLoading ? "spin" : ""} />
                {t("settings.usbScan")}
              </button>
            ) : undefined
          }
        >
          <div className="raw-usb-toggle">
            <div>
              <strong>{t("settings.showAllUsb")}</strong>
              <p className="muted small">{t("settings.showAllUsbBody")}</p>
            </div>
            <input
              type="checkbox"
              checked={showAllUsb}
              onChange={(event) => setShowAllUsb(event.target.checked)}
              aria-label={t("settings.showAllUsb")}
            />
          </div>

          {showAllUsb && (
            <>
              <div className="raw-usb-warning">
                <AlertTriangle size={15} />
                <span>{t("settings.usbDiagnosticsHint")}</span>
              </div>

              {rawLoading ? (
                <Spinner label={t("common.loading")} />
              ) : rawError ? (
                <p className="inline-warning">{rawError}</p>
              ) : rawDevices.length === 0 ? (
                <p className="muted">{t("settings.noRawUsb")}</p>
              ) : (
                <div className="table-wrap">
                  <table className="data-table compact">
                    <thead>
                      <tr>
                        <th>{t("device.location")}</th>
                        <th>{t("devices.product")}</th>
                        <th>{t("devices.vidPid")}</th>
                        <th>{t("devices.interfaces")}</th>
                        <th>{t("settings.usbStatus")}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {rawDevices.map((device) => (
                        <tr key={device.id}>
                          <td className="mono">{device.location}</td>
                          <td>
                            <strong>{device.label}</strong>
                            <div className="muted small">
                              {device.manufacturer ?? device.product ?? "—"}
                            </div>
                          </td>
                          <td className="mono">
                            {device.vendor_id.toString(16).padStart(4, "0")}:
                            {device.product_id.toString(16).padStart(4, "0")}
                          </td>
                          <td>{device.interface_count}</td>
                          <td>
                            <StatusPill tone={device.compatible ? "success" : "neutral"}>
                              {device.compatible
                                ? t("settings.compatible")
                                : t("settings.incompatible")}
                            </StatusPill>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </>
          )}
        </Card>

        <Card title={t("settings.dataDir")} icon={<CheckCircle2 size={18} />}>
          <p className="mono break">{report?.config_dir ?? "—"}</p>
        </Card>

        <Card title={t("settings.privacy")} icon={<ShieldCheck size={18} />}>
          <p className="muted">{t("settings.privacyBody")}</p>
        </Card>
      </div>
    </div>
  );
}
