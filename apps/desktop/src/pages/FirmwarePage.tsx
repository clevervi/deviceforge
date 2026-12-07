import {
  CheckCircle2,
  FileSearch,
  HardDrive,
  ShieldCheck,
  Upload,
  XCircle,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { Card } from "../components/ui/Card";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import { formatBytes } from "../services/format";
import type { FirmwareInfo, VerifyResult } from "../services/types";
import { useAppStore } from "../stores/appStore";

const KIND_LABELS: Record<string, string> = {
  android_sparse: "Android sparse image",
  android_boot: "Android boot image",
  android_ota_payload: "Android OTA payload",
  ext4: "ext4 filesystem",
  gpt: "GPT partition table",
  elf: "ELF binary",
  gzip: "gzip archive",
  tar: "tar archive",
  zip: "zip archive",
  raw: "Raw data",
};

export function FirmwarePage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const setFirmwarePath = useAppStore((state) => state.setFirmwarePath);
  const [info, setInfo] = useState<FirmwareInfo | null>(null);
  const [loading, setLoading] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [expected, setExpected] = useState("");
  const [verifying, setVerifying] = useState(false);
  const [verification, setVerification] = useState<VerifyResult | null>(null);

  const inspectPath = useCallback(
    async (path: string) => {
      setLoading(true);
      setError(null);
      setVerification(null);
      try {
        const result = await api.inspectFirmware(path);
        setInfo(result);
      } catch (caught) {
        setError(String(caught));
        setInfo(null);
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    const current = useAppStore.getState().firmwarePath;
    if (current) void inspectPath(current);
  }, [inspectPath]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    void getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "enter" || event.payload.type === "over") {
          setDragging(true);
        } else if (event.payload.type === "drop") {
          setDragging(false);
          const path = event.payload.paths[0];
          if (path) {
            setFirmwarePath(path);
            void inspectPath(path);
          }
        } else {
          setDragging(false);
        }
      })
      .then((cleanup) => {
        if (active) unlisten = cleanup;
        else cleanup();
      })
      .catch(() => undefined);

    return () => {
      active = false;
      unlisten?.();
    };
  }, [inspectPath]);

  const chooseFile = async () => {
    const result = await open({
      multiple: false,
      filters: [
        { name: "Firmware", extensions: ["img", "bin", "zip", "tar", "gz", "mbn", "elf"] },
        { name: "All files", extensions: ["*"] },
      ],
    });
    if (typeof result === "string") {
      setFirmwarePath(result);
      void inspectPath(result);
    }
  };

  const verify = async () => {
    if (!info) return;
    setVerifying(true);
    setError(null);
    try {
      setVerification(await api.verifyFirmware(info.path, expected));
    } catch (caught) {
      setError(String(caught));
    } finally {
      setVerifying(false);
    }
  };

  return (
    <div className="page-stack">
      <PageHeader
        title={t("firmware.title")}
        subtitle={t("firmware.subtitle")}
        actions={
          <button type="button" className="btn btn-ghost" onClick={() => void chooseFile()}>
            <Upload size={16} />
            {t("firmware.browse")}
          </button>
        }
      />

      {error && <ErrorBanner message={error} onClose={() => setError(null)} />}

      <div className="firmware-layout">
        <div className="page-stack">
          <div
            className={`dropzone ${dragging ? "dropzone-active" : ""}`}
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => event.preventDefault()}
          >
            <FileSearch size={38} />
            <h2>{dragging ? t("firmware.dropActive") : t("firmware.drop")}</h2>
            <button type="button" className="btn btn-primary" onClick={() => void chooseFile()}>
              <HardDrive size={16} />
              {t("firmware.browse")}
            </button>
            <p className="muted">{t("firmware.localOnly")}</p>
          </div>

          <Card title={t("firmware.info")} icon={<HardDrive size={18} />}>
            {loading ? (
              <Spinner label={t("common.loading")} />
            ) : info ? (
              <div className="kv-grid">
                <div className="span-2">
                  <span className="kv-label">{t("firmware.path")}</span>
                  <strong className="mono break">{info.path}</strong>
                </div>
                <div>
                  <span className="kv-label">{t("firmware.type")}</span>
                  <strong>{KIND_LABELS[info.kind] ?? info.kind}</strong>
                </div>
                <div>
                  <span className="kv-label">{t("firmware.size")}</span>
                  <strong>{formatBytes(info.size)}</strong>
                </div>
                <div className="span-2">
                  <span className="kv-label">{t("firmware.hash")}</span>
                  <strong className="mono break">
                    {info.sha256 ?? t("firmware.noHash")}
                  </strong>
                </div>
              </div>
            ) : (
              <p className="muted">{t("firmware.empty")}</p>
            )}
          </Card>

          <Card title={t("firmware.verify")} icon={<ShieldCheck size={18} />}>
            <div className="input-with-button">
              <input
                value={expected}
                onChange={(event) => setExpected(event.target.value)}
                placeholder={t("firmware.expected")}
                spellCheck={false}
              />
              <button
                type="button"
                className="btn btn-primary"
                onClick={() => void verify()}
                disabled={!info || verifying || expected.trim().length !== 64}
              >
                {verifying ? <Spinner /> : <CheckCircle2 size={16} />}
                {t("firmware.verifyAction")}
              </button>
            </div>
            {verification && (
              <div className={`verify-result ${verification.valid ? "valid" : "invalid"}`}>
                {verification.valid ? <CheckCircle2 size={17} /> : <XCircle size={17} />}
                <span>
                  {verification.valid ? t("firmware.valid") : t("firmware.invalid")}
                </span>
              </div>
            )}
          </Card>
        </div>

        <div className="page-stack">
          <Card title={t("firmware.title")} icon={<FileSearch size={18} />}>
            <div className="stacked">
              <StatusPill tone="info">{t("common.offline")}</StatusPill>
              <p className="muted">{t("firmware.localOnly")}</p>
              {info && (
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => {
                    setFirmwarePath(info.path);
                    navigate("/operations");
                  }}
                >
                  <Upload size={16} />
                  {t("firmware.useForFlash")}
                </button>
              )}
            </div>
          </Card>
          <Card title={t("operations.warnings")} icon={<ShieldCheck size={18} />}>
            <p className="muted">{t("firmware.compatibilityWarning")}</p>
          </Card>
        </div>
      </div>
    </div>
  );
}
