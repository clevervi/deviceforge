import { HelpCircle, Settings, Smartphone } from "lucide-react";
import { Link } from "react-router-dom";
import { useI18n } from "../../i18n";
import { Card } from "../ui/Card";

const STEPS = [
  "help.stepMode",
  "help.stepDebug",
  "help.stepAuthorize",
  "help.stepTools",
  "help.stepFastboot",
  "help.stepCable",
] as const;

export function PhoneHelp() {
  const { t } = useI18n();

  return (
    <Card
      title={t("help.phoneTitle")}
      subtitle={t("help.phoneBody")}
      icon={<HelpCircle size={18} />}
    >
      <ol className="help-steps">
        {STEPS.map((step) => (
          <li key={step}>{t(step)}</li>
        ))}
      </ol>
      <p className="muted small help-diagnostic">{t("help.diagnosticHint")}</p>
      <div className="inline-actions">
        <Link to="/settings" className="btn btn-ghost btn-small">
          <Settings size={14} />
          {t("help.openSettings")}
        </Link>
        <Link to="/devices" className="btn btn-ghost btn-small">
          <Smartphone size={14} />
          {t("nav.devices")}
        </Link>
      </div>
    </Card>
  );
}
