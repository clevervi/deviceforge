import { BookOpen, Code2, Info, ShieldCheck, Zap } from "lucide-react";
import { useEffect, useState } from "react";
import { Card } from "../components/ui/Card";
import { PageHeader } from "../components/ui/PageHeader";
import { StatusPill } from "../components/ui/StatusPill";
import { useI18n } from "../i18n";
import { api } from "../services/api";

export function AboutPage() {
  const { t } = useI18n();
  const [version, setVersion] = useState("0.1.0");

  useEffect(() => {
    void api
      .getAppVersion()
      .then(setVersion)
      .catch(() => undefined);
  }, []);

  return (
    <div className="page-stack">
      <PageHeader title={t("about.title")} subtitle={t("about.subtitle")} />

      <div className="about-hero">
        <div className="about-mark">
          <Zap size={34} />
        </div>
        <div>
          <h2>DeviceForge</h2>
          <p>{t("about.subtitle")}</p>
          <div className="tag-row">
            <StatusPill tone="success">v{version}</StatusPill>
            <StatusPill tone="info">MIT OR Apache-2.0</StatusPill>
            <StatusPill tone="neutral">{t("common.offline")}</StatusPill>
          </div>
        </div>
      </div>

      <div className="detail-grid">
        <Card title={t("about.scope")} icon={<Info size={18} />}>
          <p className="muted">{t("about.scopeBody")}</p>
          <p className="muted">{t("about.disclaimer")}</p>
        </Card>

        <Card title={t("about.decisions")} icon={<BookOpen size={18} />}>
          <p className="muted">
            {t("about.decisions")}: <span className="mono">docs/decisions/</span>
          </p>
          <p className="muted">
            <Code2 size={14} /> <span className="mono">github.com/clevervi/deviceforge</span>
          </p>
          <div className="inline-actions">
            <StatusPill tone="success">ADB</StatusPill>
            <StatusPill tone="success">Fastboot</StatusPill>
            <StatusPill tone="warning">MediaTek BROM</StatusPill>
            <StatusPill tone="warning">Qualcomm EDL</StatusPill>
            <StatusPill tone="neutral">{t("about.detectionOnly")}</StatusPill>
          </div>
        </Card>
      </div>

      <Card title={t("settings.privacy")} icon={<ShieldCheck size={18} />}>
        <p className="muted">{t("settings.privacyBody")}</p>
        <p className="muted">{t("about.disclaimer")}</p>
      </Card>
    </div>
  );
}
