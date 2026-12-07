import { Languages, Moon, ShieldCheck, Sun } from "lucide-react";
import { useI18n } from "../../i18n";
import { useAppStore } from "../../stores/appStore";
import { StatusPill } from "../ui/StatusPill";

export function Topbar() {
  const { t } = useI18n();
  const theme = useAppStore((state) => state.theme);
  const setTheme = useAppStore((state) => state.setTheme);
  const language = useAppStore((state) => state.language);
  const setLanguage = useAppStore((state) => state.setLanguage);

  return (
    <header className="topbar">
      <div className="topbar-left">
        <StatusPill tone="success">
          <ShieldCheck size={13} />
          {t("common.offline")}
        </StatusPill>
      </div>
      <div className="topbar-right">
        <button
          type="button"
          className="icon-button"
          onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
          title={theme === "dark" ? t("topbar.light") : t("topbar.dark")}
          aria-label={theme === "dark" ? t("topbar.light") : t("topbar.dark")}
        >
          {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
        </button>
        <button
          type="button"
          className="language-button"
          onClick={() => setLanguage(language === "es" ? "en" : "es")}
          title={t("topbar.language")}
        >
          <Languages size={16} />
          <span>{language.toUpperCase()}</span>
        </button>
      </div>
    </header>
  );
}
