import {
  Cable,
  FileDown,
  FileUp,
  HardDrive,
  Play,
  RefreshCw,
  ShieldAlert,
  Smartphone,
  Terminal,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { open, save } from "@tauri-apps/plugin-dialog";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { Card } from "../components/ui/Card";
import { EmptyState } from "../components/ui/EmptyState";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { PhoneHelp } from "../components/devices/PhoneHelp";
import { useDashboard } from "../hooks/useDashboard";
import { useI18n, type MessageKey } from "../i18n";
import { api } from "../services/api";
import { formatBytes, maskSerial, modeLabel } from "../services/format";
import type {
  AdbDevice,
  DeviceSummary,
  PreparedErase,
  PreparedFlash,
  ProtocolInfo,
} from "../services/types";
import { useAppStore } from "../stores/appStore";

type Source = "usb" | "adb";
type Operation = {
  id: string;
  label: MessageKey;
};

const FASTBOOT_OPERATIONS: Operation[] = [
  { id: "getvar", label: "operations.getvar" },
  { id: "flash", label: "operations.flash" },
  { id: "erase", label: "operations.erase" },
  { id: "reboot", label: "operations.reboot" },
];

const ADB_OPERATIONS: Operation[] = [
  { id: "info", label: "operations.info" },
  { id: "shell", label: "operations.shell" },
  { id: "push", label: "operations.push" },
  { id: "pull", label: "operations.pull" },
  { id: "reboot", label: "operations.reboot" },
];

export function OperationsPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const { data, loading, error: dashboardError, refresh } = useDashboard();
  const firmwarePath = useAppStore((state) => state.firmwarePath);
  const setFirmwarePath = useAppStore((state) => state.setFirmwarePath);

  const [source, setSource] = useState<Source>(
    searchParams.get("adb") ? "adb" : "usb",
  );
  const [usbId, setUsbId] = useState(searchParams.get("device") ?? "");
  const [adbSerial, setAdbSerial] = useState(searchParams.get("adb") ?? "");
  const [protocol, setProtocol] = useState("");
  const [operation, setOperation] = useState("");
  const [partition, setPartition] = useState("boot");
  const [imagePath, setImagePath] = useState(firmwarePath ?? "");
  const [variable, setVariable] = useState("product");
  const [shellCommand, setShellCommand] = useState("getprop ro.product.model");
  const [remotePath, setRemotePath] = useState("/sdcard/");
  const [localPath, setLocalPath] = useState("");
  const [target, setTarget] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [preparedFlash, setPreparedFlash] = useState<PreparedFlash | null>(null);
  const [preparedErase, setPreparedErase] = useState<PreparedErase | null>(null);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [confirmKind, setConfirmKind] = useState<"flash" | "erase" | null>(null);

  const devices = data?.devices ?? [];
  const adbDevices = data?.adb_devices ?? [];
  const protocolMetadata = data?.protocols ?? [];
  const selectedUsb =
    devices.find((device) => device.id === usbId) ?? null;
  const selectedAdb =
    adbDevices.find((device) => device.serial === adbSerial) ?? null;

  useEffect(() => {
    if (!usbId && devices[0]) setUsbId(devices[0].id);
    if (!adbSerial && adbDevices[0]) setAdbSerial(adbDevices[0].serial);
  }, [adbDevices, adbSerial, devices, usbId]);

  useEffect(() => {
    if (source === "usb" && devices.length === 0 && adbDevices.length > 0) {
      setSource("adb");
    }
  }, [adbDevices.length, devices.length, source]);

  const protocolOptions = useMemo(() => {
    if (source === "adb") return ["adb"];
    if (!selectedUsb) return [];
    return Array.from(
      new Set(
        selectedUsb.protocols
          .map((match) => match.protocol)
          .filter((id) => id !== "adb"),
      ),
    );
  }, [selectedUsb, source]);

  useEffect(() => {
    if (!protocolOptions.includes(protocol)) {
      setProtocol(protocolOptions[0] ?? "");
    }
  }, [protocol, protocolOptions]);

  const operations = useMemo<Operation[]>(() => {
    if (source === "adb") return ADB_OPERATIONS;
    switch (protocol) {
      case "fastboot":
        return FASTBOOT_OPERATIONS;
      case "mtk-brom":
        return [{ id: "handshake", label: "operations.mtk" }];
      case "qualcomm-edl":
        return [{ id: "hello", label: "operations.edl" }];
      default:
        return [];
    }
  }, [protocol, source]);

  useEffect(() => {
    if (!operations.some((item) => item.id === operation)) {
      setOperation(operations[0]?.id ?? "");
    }
  }, [operation, operations]);

  const metadata = protocolMetadata.find((item) => item.id === protocol);
  const selectedDevice = source === "adb" ? selectedAdb : selectedUsb;
  const serial = source === "adb" ? adbSerial : selectedUsb?.serial ?? null;
  const noDevices = devices.length === 0 && adbDevices.length === 0;
  const mtpCandidate =
    source === "usb" && selectedUsb?.modes.includes("mtp") === true;

  const chooseImage = async () => {
    const result = await open({
      multiple: false,
      filters: [
        { name: "Firmware", extensions: ["img", "bin", "zip", "tar", "gz", "mbn", "elf"] },
        { name: "All files", extensions: ["*"] },
      ],
    });
    if (typeof result === "string") {
      setImagePath(result);
      setFirmwarePath(result);
    }
  };

  const chooseLocal = async () => {
    const result = await open({ multiple: false });
    if (typeof result === "string") setLocalPath(result);
  };

  const chooseSave = async () => {
    const result = await save({
      defaultPath: localPath || "deviceforge-download.bin",
    });
    if (typeof result === "string") setLocalPath(result);
  };

  const startJob = async (job: Promise<string>, successMessage = t("operations.jobStarted")) => {
    setBusy(true);
    setError(null);
    setMessage(null);
    try {
      await job;
      setMessage(successMessage);
      navigate("/activity");
    } catch (caught) {
      setError(String(caught));
    } finally {
      setBusy(false);
    }
  };

  const prepareFlash = async () => {
    if (!selectedUsb || source !== "usb") return;
    if (!partition.trim() || !imagePath) {
      setError(t("operations.selectFirst"));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const prepared = await api.prepareFlash(
        selectedUsb.id,
        partition.trim(),
        imagePath,
      );
      setPreparedFlash(prepared);
      setConfirmKind("flash");
      setConfirmOpen(true);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setBusy(false);
    }
  };

  const prepareErase = async () => {
    if (!selectedUsb || source !== "usb") return;
    if (!partition.trim()) {
      setError(t("operations.selectFirst"));
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const prepared = await api.prepareErase(selectedUsb.id, partition.trim());
      setPreparedErase(prepared);
      setConfirmKind("erase");
      setConfirmOpen(true);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setBusy(false);
    }
  };

  const confirmOperation = async () => {
    setBusy(true);
    setError(null);
    try {
      if (confirmKind === "flash" && preparedFlash) {
        await api.executeFlash(preparedFlash.token);
      } else if (confirmKind === "erase" && preparedErase) {
        await api.executeErase(preparedErase.token);
      }
      setConfirmOpen(false);
      setPreparedFlash(null);
      setPreparedErase(null);
      setMessage(t("operations.jobStarted"));
      navigate("/activity");
    } catch (caught) {
      setError(String(caught));
    } finally {
      setBusy(false);
    }
  };

  const runFastboot = async () => {
    if (!selectedUsb) return;
    if (operation === "getvar") {
      await startJob(api.startFastbootGetvar(selectedUsb.serial, variable));
    } else if (operation === "flash") {
      await prepareFlash();
    } else if (operation === "erase") {
      await prepareErase();
    } else if (operation === "reboot") {
      await startJob(api.startFastbootReboot(selectedUsb.serial, target || null));
    }
  };

  const runAdb = async () => {
    if (!selectedAdb) return;
    const serialValue = selectedAdb.serial;
    if (operation === "info") {
      await startJob(api.startAdbInfo(serialValue));
    } else if (operation === "shell") {
      await startJob(api.startAdbShell(serialValue, shellCommand));
    } else if (operation === "push") {
      await startJob(api.startAdbPush(serialValue, localPath, remotePath));
    } else if (operation === "pull") {
      await startJob(api.startAdbPull(serialValue, remotePath, localPath));
    } else if (operation === "reboot") {
      await startJob(api.startAdbReboot(serialValue, target || null));
    }
  };

  const runCurrent = async () => {
    setError(null);
    if (source === "adb") {
      await runAdb();
    } else if (operation === "handshake") {
      await startJob(api.startMtkHandshake(serial));
    } else if (operation === "hello") {
      await startJob(api.startEdlHello(serial));
    } else {
      await runFastboot();
    }
  };

  if (loading && !data) {
    return (
      <div className="page-loading">
        <Spinner label={t("common.loading")} />
      </div>
    );
  }

  if (noDevices) {
    return (
      <div className="page-stack">
        <PageHeader title={t("operations.title")} subtitle={t("operations.subtitle")} />
        <EmptyState
          icon={<Cable size={30} />}
          title={t("operations.noDevice")}
          body={t("dashboard.noDevicesBody")}
          action={
            <Link to="/devices" className="btn btn-primary">
              {t("nav.devices")}
            </Link>
          }
        />
        <PhoneHelp />
      </div>
    );
  }

  const flashDialogOpen =
    confirmOpen && confirmKind === "flash" && preparedFlash !== null;
  const eraseDialogOpen =
    confirmOpen && confirmKind === "erase" && preparedErase !== null;

  return (
    <div className="page-stack">
      <PageHeader
        title={t("operations.title")}
        subtitle={t("operations.subtitle")}
        actions={
          <button
            type="button"
            className="btn btn-ghost"
            onClick={() => void refresh()}
            disabled={busy}
          >
            <RefreshCw size={16} />
            {t("common.refresh")}
          </button>
        }
      />

      {dashboardError && <ErrorBanner message={dashboardError} />}
      {error && <ErrorBanner message={error} onClose={() => setError(null)} />}
      {message && (
        <div className="notice-banner">
          <ShieldAlert size={16} />
          {message}
        </div>
      )}

      <div className="operations-layout">
        <div className="page-stack">
          <Card>
            <div className="segmented">
              <button
                type="button"
                className={source === "usb" ? "segment-active" : ""}
                onClick={() => setSource("usb")}
              >
                <Cable size={15} /> USB
              </button>
              <button
                type="button"
                className={source === "adb" ? "segment-active" : ""}
                onClick={() => setSource("adb")}
              >
                <Terminal size={15} /> ADB
              </button>
            </div>

            {source === "usb" ? (
              <div className="form-grid">
                <label className="field">
                  <span>{t("operations.usbDevice")}</span>
                  <select
                    value={usbId}
                    onChange={(event) => setUsbId(event.target.value)}
                  >
                    {devices.map((device) => (
                      <option key={device.id} value={device.id}>
                        {device.label} · {device.location}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="field">
                  <span>{t("operations.protocol")}</span>
                  <select
                    value={protocol}
                    onChange={(event) => setProtocol(event.target.value)}
                    disabled={protocolOptions.length === 0}
                  >
                    {protocolOptions.length === 0 && (
                      <option value="">{t("operations.noProtocol")}</option>
                    )}
                    {protocolOptions.map((id) => (
                      <option key={id} value={id}>
                        {protocolMetadata.find((item) => item.id === id)?.name ?? id}
                      </option>
                    ))}
                  </select>
                </label>
                {operations.length > 0 && (
                  <label className="field">
                    <span>{t("operations.operation")}</span>
                    <select
                      value={operation}
                      onChange={(event) => setOperation(event.target.value)}
                    >
                      {operations.map((item) => (
                        <option key={item.id} value={item.id}>
                          {t(item.label)}
                        </option>
                      ))}
                    </select>
                  </label>
                )}
              </div>
            ) : (
              <div className="form-grid">
                <label className="field">
                  <span>{t("operations.adbDevice")}</span>
                  <select
                    value={adbSerial}
                    onChange={(event) => setAdbSerial(event.target.value)}
                    disabled={adbDevices.length === 0}
                  >
                    {adbDevices.length === 0 && (
                      <option value="">{t("operations.noAdb")}</option>
                    )}
                    {adbDevices.map((device) => (
                      <option key={device.serial} value={device.serial}>
                        {device.model ?? device.product ?? maskSerial(device.serial)} ·{" "}
                        {maskSerial(device.serial)}
                      </option>
                    ))}
                  </select>
                </label>
                <label className="field">
                  <span>{t("operations.operation")}</span>
                  <select
                    value={operation}
                    onChange={(event) => setOperation(event.target.value)}
                  >
                    {ADB_OPERATIONS.map((item) => (
                      <option key={item.id} value={item.id}>
                        {t(item.label)}
                      </option>
                    ))}
                  </select>
                </label>
              </div>
            )}

            <div className="form-divider" />

            {source === "adb" && adbDevices.length === 0 ? (
              <EmptyState
                icon={<Terminal size={24} />}
                title={t("devices.adbEmpty")}
                body={t("devices.adbEmptyBody")}
              />
            ) : mtpCandidate ? (
              <EmptyState
                icon={<Smartphone size={24} />}
                title={t("operations.mtpTitle")}
                body={t("operations.mtpBody")}
              />
            ) : operations.length === 0 ? (
              <EmptyState
                icon={<ShieldAlert size={24} />}
                title={t("operations.detectionOnly")}
                body={t("operations.detectionOnlyBody")}
              />
            ) : source === "adb" ? (
              <AdbForm
                operation={operation}
                shellCommand={shellCommand}
                setShellCommand={setShellCommand}
                remotePath={remotePath}
                setRemotePath={setRemotePath}
                localPath={localPath}
                setLocalPath={setLocalPath}
                target={target}
                setTarget={setTarget}
                onPickLocal={() => void chooseLocal()}
                onPickSave={() => void chooseSave()}
              />
            ) : protocol === "fastboot" ? (
              <FastbootForm
                operation={operation}
                variable={variable}
                setVariable={setVariable}
                partition={partition}
                setPartition={setPartition}
                imagePath={imagePath}
                setImagePath={(value) => {
                  setImagePath(value);
                  setFirmwarePath(value);
                }}
                onPickImage={() => void chooseImage()}
                target={target}
                setTarget={setTarget}
              />
            ) : (
              <p className="muted">
                {protocol === "mtk-brom"
                  ? t("operations.mtkBody")
                  : t("operations.edlBody")}
              </p>
            )}

            <div className="form-actions">
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => void runCurrent()}
                disabled={
                  busy ||
                  !selectedDevice ||
                  operations.length === 0 ||
                  (source === "adb" && !selectedAdb)
                }
              >
                {busy ? <Spinner /> : <Play size={16} />}
                {operation === "flash"
                  ? t("operations.prepare")
                  : operation === "erase"
                    ? t("operations.prepare")
                    : t("common.run")}
              </button>
            </div>
          </Card>

          {selectedDevice && (
            <Card title={t("operations.device")} icon={<Smartphone size={18} />}>
              <DeviceSummaryRow device={selectedDevice} />
            </Card>
          )}
        </div>

        <div className="page-stack">
          <Card title={t("operations.protocol")} icon={<ShieldAlert size={18} />}>
            {metadata ? (
              <ProtocolSummary protocol={metadata} />
            ) : (
              <p className="muted">{t("operations.protocolHint")}</p>
            )}
          </Card>
          <Card title={t("operations.risk")} icon={<ShieldAlert size={18} />}>
            <p className="muted">
              {source === "adb"
                ? t("operations.adbHint")
                : mtpCandidate
                  ? t("operations.mtpRisk")
                  : protocol === "fastboot"
                    ? t("operations.usbRiskHint")
                    : protocol === "mtk-brom" || protocol === "qualcomm-edl"
                      ? t("operations.negotiationHint")
                      : t("operations.protocolHint")}
            </p>
            <div className="info-strip vertical">
              <span>{t("operations.riskFlash")}</span>
              <span>{t("operations.riskAdb")}</span>
              <span>{t("operations.riskNegotiation")}</span>
            </div>
          </Card>
        </div>
      </div>

      <ConfirmDialog
        open={flashDialogOpen}
        title={t("operations.confirmTitle")}
        confirmLabel={t("operations.confirmFlash")}
        busy={busy}
        onConfirm={() => void confirmOperation()}
        onCancel={() => !busy && setConfirmOpen(false)}
      >
        {preparedFlash && (
          <ConfirmSummary
            device={preparedFlash.device}
            entityLabel={t("operations.partition")}
            entity={preparedFlash.plan.partition}
            image={preparedFlash.plan.image}
            size={preparedFlash.plan.size}
            sha256={preparedFlash.plan.sha256}
            warnings={preparedFlash.warnings}
          />
        )}
      </ConfirmDialog>

      <ConfirmDialog
        open={eraseDialogOpen}
        title={t("operations.confirmTitle")}
        confirmLabel={t("operations.confirmErase")}
        busy={busy}
        onConfirm={() => void confirmOperation()}
        onCancel={() => !busy && setConfirmOpen(false)}
      >
        {preparedErase && (
          <ConfirmSummary
            device={preparedErase.device}
            entityLabel={t("operations.partition")}
            entity={preparedErase.partition}
            warnings={preparedErase.warnings}
          />
        )}
      </ConfirmDialog>
    </div>
  );
}

function FastbootForm({
  operation,
  variable,
  setVariable,
  partition,
  setPartition,
  imagePath,
  setImagePath,
  onPickImage,
  target,
  setTarget,
}: {
  operation: string;
  variable: string;
  setVariable: (value: string) => void;
  partition: string;
  setPartition: (value: string) => void;
  imagePath: string;
  setImagePath: (value: string) => void;
  onPickImage: () => void;
  target: string;
  setTarget: (value: string) => void;
}) {
  const { t } = useI18n();
  if (operation === "getvar") {
    return (
      <label className="field">
        <span>{t("operations.var")}</span>
        <input value={variable} onChange={(event) => setVariable(event.target.value)} />
      </label>
    );
  }
  if (operation === "reboot") {
    return (
      <label className="field">
        <span>{t("operations.target")}</span>
        <select value={target} onChange={(event) => setTarget(event.target.value)}>
          <option value="">{t("operations.normal")}</option>
          <option value="bootloader">{t("operations.targetBootloader")}</option>
          <option value="recovery">{t("operations.targetRecovery")}</option>
          <option value="fastbootd">{t("operations.targetFastbootd")}</option>
        </select>
      </label>
    );
  }
  return (
    <div className="form-grid">
      <label className="field">
        <span>{t("operations.partition")}</span>
        <input value={partition} onChange={(event) => setPartition(event.target.value)} />
      </label>
      {operation === "flash" && (
        <label className="field">
          <span>{t("operations.image")}</span>
          <div className="input-with-button">
            <input
              value={imagePath}
              onChange={(event) => setImagePath(event.target.value)}
              placeholder="C:\\firmware\\boot.img"
            />
            <button type="button" className="btn btn-ghost btn-small" onClick={onPickImage}>
              <HardDrive size={14} />
              {t("common.browse")}
            </button>
          </div>
        </label>
      )}
    </div>
  );
}

function AdbForm({
  operation,
  shellCommand,
  setShellCommand,
  remotePath,
  setRemotePath,
  localPath,
  setLocalPath,
  target,
  setTarget,
  onPickLocal,
  onPickSave,
}: {
  operation: string;
  shellCommand: string;
  setShellCommand: (value: string) => void;
  remotePath: string;
  setRemotePath: (value: string) => void;
  localPath: string;
  setLocalPath: (value: string) => void;
  target: string;
  setTarget: (value: string) => void;
  onPickLocal: () => void;
  onPickSave: () => void;
}) {
  const { t } = useI18n();
  if (operation === "shell") {
    return (
      <label className="field">
        <span>{t("operations.command")}</span>
        <input value={shellCommand} onChange={(event) => setShellCommand(event.target.value)} />
        <small className="muted">{t("operations.shellWarning")}</small>
      </label>
    );
  }
  if (operation === "push") {
    return (
      <div className="form-grid">
        <label className="field">
          <span>{t("operations.local")}</span>
          <div className="input-with-button">
            <input value={localPath} onChange={(event) => setLocalPath(event.target.value)} />
            <button type="button" className="btn btn-ghost btn-small" onClick={onPickLocal}>
              <FileUp size={14} />
              {t("common.browse")}
            </button>
          </div>
        </label>
        <label className="field">
          <span>{t("operations.remote")}</span>
          <input value={remotePath} onChange={(event) => setRemotePath(event.target.value)} />
        </label>
      </div>
    );
  }
  if (operation === "pull") {
    return (
      <div className="form-grid">
        <label className="field">
          <span>{t("operations.remote")}</span>
          <input value={remotePath} onChange={(event) => setRemotePath(event.target.value)} />
        </label>
        <label className="field">
          <span>{t("operations.local")}</span>
          <div className="input-with-button">
            <input value={localPath} onChange={(event) => setLocalPath(event.target.value)} />
            <button type="button" className="btn btn-ghost btn-small" onClick={onPickSave}>
              <FileDown size={14} />
              {t("operations.saveAs")}
            </button>
          </div>
        </label>
      </div>
    );
  }
  if (operation === "reboot") {
    return (
      <label className="field">
        <span>{t("operations.target")}</span>
        <select value={target} onChange={(event) => setTarget(event.target.value)}>
          <option value="">{t("operations.normal")}</option>
          <option value="bootloader">{t("operations.targetBootloader")}</option>
          <option value="recovery">{t("operations.targetRecovery")}</option>
          <option value="fastbootd">{t("operations.targetFastbootd")}</option>
        </select>
      </label>
    );
  }
  return <p className="muted">{t("operations.info")}</p>;
}

function DeviceSummaryRow({ device }: { device: DeviceSummary | AdbDevice | null }) {
  const { t } = useI18n();
  if (!device) return null;
  const isUsb = "vendor_id" in device;
  return (
    <div className="device-summary-row">
      <div>
        <strong>{isUsb ? device.label : device.model ?? device.product ?? t("common.unknown")}</strong>
        <span>
          {isUsb
            ? device.profile?.vendor_name ?? device.manufacturer ?? t("common.unknown")
            : t("devices.adb")}
        </span>
      </div>
      <div className="mono">{maskSerial(device.serial)}</div>
      <div className="mono">
        {isUsb
          ? `${device.vendor_id.toString(16).padStart(4, "0")}:${device.product_id
              .toString(16)
              .padStart(4, "0")}`
          : device.transport_id ?? "—"}
      </div>
      <div>{isUsb ? device.modes.map(modeLabel).join(", ") : device.state}</div>
    </div>
  );
}

function ProtocolSummary({ protocol }: { protocol: ProtocolInfo }) {
  return (
    <div className="stacked">
      <div className="capability-heading">
        <strong>{protocol.name}</strong>
        <StatusPill tone={protocol.validation === "IMPLEMENTED" ? "success" : "warning"}>
          {protocol.validation}
        </StatusPill>
      </div>
      <p className="muted">{protocol.description}</p>
      <div className="tag-row">
        {protocol.capabilities.map((capability) => (
          <span className="tag" key={capability}>
            {capability}
          </span>
        ))}
      </div>
      <ul className="limitation-list">
        {protocol.limitations.map((limitation) => (
          <li key={limitation}>{limitation}</li>
        ))}
      </ul>
    </div>
  );
}

function ConfirmSummary({
  device,
  entityLabel,
  entity,
  image,
  size,
  sha256,
  warnings,
}: {
  device: DeviceSummary;
  entityLabel: string;
  entity: string;
  image?: string;
  size?: number;
  sha256?: string | null;
  warnings: string[];
}) {
  const { t } = useI18n();
  const localizeWarning = (warning: string): string => {
    if (warning.startsWith("Model-specific compatibility")) {
      return t("operations.warningModel");
    }
    if (warning.startsWith("Erase permanently")) {
      return t("operations.warningErase");
    }
    if (warning.startsWith("The confirmation token")) {
      return t("operations.warningToken");
    }
    if (warning.startsWith("No serial was exposed")) {
      return t("operations.warningSerial");
    }
    return warning;
  };
  return (
    <div className="confirm-summary">
      <div className="kv-grid">
        <div>
          <span className="kv-label">{t("operations.device")}</span>
          <strong>{device.label}</strong>
        </div>
        <div>
          <span className="kv-label">{t("devices.serial")}</span>
          <strong className="mono">{maskSerial(device.serial)}</strong>
        </div>
        <div>
          <span className="kv-label">{entityLabel}</span>
          <strong className="mono">{entity}</strong>
        </div>
        <div>
          <span className="kv-label">{t("operations.risk")}</span>
          <StatusPill tone="danger">{t("operations.destructive")}</StatusPill>
        </div>
        {image && (
          <div className="span-2">
            <span className="kv-label">{t("operations.image")}</span>
            <strong className="mono break">{image}</strong>
          </div>
        )}
        {size !== undefined && (
          <div>
            <span className="kv-label">{t("operations.size")}</span>
            <strong>{formatBytes(size)}</strong>
          </div>
        )}
        {sha256 && (
          <div className="span-2">
            <span className="kv-label">{t("operations.hash")}</span>
            <strong className="mono break">{sha256}</strong>
          </div>
        )}
      </div>
      {warnings.length > 0 && (
        <div className="warning-list">
          <ShieldAlert size={16} />
          <ul>
            {warnings.map((warning) => (
              <li key={warning}>{localizeWarning(warning)}</li>
            ))}
          </ul>
        </div>
      )}
      <p className="muted">{t("operations.confirmBody")}</p>
    </div>
  );
}
