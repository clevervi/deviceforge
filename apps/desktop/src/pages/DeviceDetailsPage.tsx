import {
  ArrowLeft,
  Cable,
  CheckCircle2,
  Cpu,
  ShieldCheck,
  Smartphone,
  Wrench,
} from "lucide-react";
import { useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import { ProtocolBadge } from "../components/devices/ProtocolBadge";
import { Card } from "../components/ui/Card";
import { EmptyState } from "../components/ui/EmptyState";
import { ErrorBanner } from "../components/ui/ErrorBanner";
import { PageHeader } from "../components/ui/PageHeader";
import { Spinner } from "../components/ui/Spinner";
import { StatusPill } from "../components/ui/StatusPill";
import { useI18n } from "../i18n";
import { api } from "../services/api";
import { chipsetLabel, hex, maskSerial, modeLabel, platformLabel } from "../services/format";
import type { DeviceDetails, ProtocolInfo } from "../services/types";

export function DeviceDetailsPage() {
  const { t } = useI18n();
  const navigate = useNavigate();
  const { id = "" } = useParams();
  const [details, setDetails] = useState<DeviceDetails | null>(null);
  const [protocols, setProtocols] = useState<ProtocolInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setLoading(true);
    setError(null);

    void Promise.all([
      api.getDeviceDetails(decodeURIComponent(id)),
      api.listProtocols(),
    ])
      .then(([deviceDetails, protocolList]) => {
        if (!active) return;
        setDetails(deviceDetails);
        setProtocols(protocolList);
      })
      .catch((caught) => {
        if (active) setError(String(caught));
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [id]);

  if (loading) {
    return (
      <div className="page-loading">
        <Spinner label={t("common.loading")} />
      </div>
    );
  }

  if (error || !details) {
    return (
      <div className="page-stack">
        <button type="button" className="btn btn-ghost" onClick={() => navigate("/devices")}>
          <ArrowLeft size={16} />
          {t("device.back")}
        </button>
        <ErrorBanner message={error ?? t("device.notFound")} />
      </div>
    );
  }

  const device = details.device;
  const metadata = protocols.filter((protocol) =>
    device.protocols.some((match) => match.protocol === protocol.id),
  );
  const profileName =
    device.profile?.profile_id === "generic-mtp"
      ? t("device.mtpProfile")
      : device.profile?.profile_name;

  return (
    <div className="page-stack">
      <button type="button" className="btn btn-ghost back-button" onClick={() => navigate("/devices")}>
        <ArrowLeft size={16} />
        {t("device.back")}
      </button>

      <PageHeader
        title={device.label}
        subtitle={`${device.profile?.vendor_name ?? device.manufacturer ?? t("common.unknown")} · ${device.location}`}
        eyebrow={t("device.eyebrow")}
        actions={
          <Link
            to={`/operations?device=${encodeURIComponent(device.id)}`}
            className="btn btn-primary"
          >
            <Wrench size={16} />
            {t("device.openOperations")}
          </Link>
        }
      />

      <div className="detail-grid">
        <Card title={t("device.overview")} icon={<Smartphone size={18} />}>
          <div className="kv-grid detail-kv">
            <div>
              <span className="kv-label">{t("devices.vidPid")}</span>
              <strong className="mono">
                {hex(device.vendor_id, 4)}:{hex(device.product_id, 4)}
              </strong>
            </div>
            <div>
              <span className="kv-label">{t("device.location")}</span>
              <strong className="mono">{device.location}</strong>
            </div>
            <div>
              <span className="kv-label">{t("devices.serial")}</span>
              <strong className="mono">{maskSerial(device.serial)}</strong>
            </div>
            <div>
              <span className="kv-label">{t("device.mode")}</span>
              <strong>{device.modes.map(modeLabel).join(", ") || "—"}</strong>
            </div>
            <div>
              <span className="kv-label">{t("device.platform")}</span>
              <strong>{platformLabel(device.profile?.platform)}</strong>
            </div>
            <div>
              <span className="kv-label">{t("device.chipset")}</span>
              <strong>{chipsetLabel(device.profile?.chipset)}</strong>
            </div>
            <div>
              <span className="kv-label">{t("device.profile")}</span>
              <strong>{profileName ?? "—"}</strong>
            </div>
            <div>
              <span className="kv-label">{t("device.confidence")}</span>
              <strong>{device.profile ? `${device.profile.confidence}%` : "—"}</strong>
            </div>
          </div>
          {device.profile?.note && (
            <p className="muted detail-note">
              {device.profile.profile_id === "generic-mtp"
                ? t("operations.mtpBody")
                : device.profile.note}
            </p>
          )}
        </Card>

        <Card title={t("device.protocols")} icon={<Cable size={18} />}>
          {device.protocols.length === 0 ? (
            <EmptyState
              icon={<Cable size={24} />}
              title={t("device.noProtocols")}
              body={t("device.protocolsHint")}
            />
          ) : (
            <div className="protocol-stack">
              {device.protocols.map((protocol) => (
                <div className="protocol-row" key={`${protocol.protocol}-${protocol.mode}`}>
                  <div>
                    <ProtocolBadge protocol={protocol.protocol} />
                    <span className="muted mono">{modeLabel(protocol.mode)}</span>
                  </div>
                  <StatusPill tone="info">{protocol.confidence}%</StatusPill>
                  <p>{protocol.evidence}</p>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>

      <div className="detail-grid">
        <Card title={t("device.capabilities")} icon={<CheckCircle2 size={18} />}>
          {metadata.length === 0 ? (
            <p className="muted">{t("device.noCapabilities")}</p>
          ) : (
            <div className="capability-stack">
              {metadata.map((protocol) => (
                <div className="capability-block" key={protocol.id}>
                  <div className="capability-heading">
                    <strong>{protocol.name}</strong>
                    <StatusPill
                      tone={
                        protocol.validation === "IMPLEMENTED"
                          ? "success"
                          : "warning"
                      }
                    >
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
                  {protocol.limitations.length > 0 && (
                    <ul className="limitation-list">
                      {protocol.limitations.map((limitation) => (
                        <li key={limitation}>{limitation}</li>
                      ))}
                    </ul>
                  )}
                </div>
              ))}
            </div>
          )}
        </Card>

        <Card title={t("device.interfaces")} icon={<Cpu size={18} />}>
          {details.interfaces.length === 0 ? (
            <p className="muted">{t("device.noInterfaces")}</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table compact">
                <thead>
                  <tr>
                    <th>#</th>
                    <th>{t("device.class")}</th>
                    <th>{t("device.subclass")}</th>
                    <th>{t("device.protocolCode")}</th>
                    <th>{t("device.endpoints")}</th>
                  </tr>
                </thead>
                <tbody>
                  {details.interfaces.map((iface) => (
                    <tr key={`${iface.number}-${iface.class_code}`}>
                      <td className="mono">{iface.number}</td>
                      <td className="mono">{hex(iface.class_code)}</td>
                      <td className="mono">{hex(iface.subclass_code)}</td>
                      <td className="mono">{hex(iface.protocol_code)}</td>
                      <td>
                        {iface.endpoints.length === 0
                          ? "—"
                          : iface.endpoints
                              .map(
                                (endpoint) =>
                                  `${hex(endpoint.address)} ${endpoint.direction}`,
                              )
                              .join(", ")}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Card>
      </div>

      <Card title={t("device.info")} icon={<ShieldCheck size={18} />}>
        <div className="info-strip">
          <span>
            {t("device.confidence")}: {device.profile?.confidence ?? 0}%
          </span>
          <span>
            {t("devices.interfaces")}: {device.interface_count}
          </span>
          <span>
            {t("device.protocols")}: {device.protocols.length}
          </span>
        </div>
      </Card>
    </div>
  );
}
