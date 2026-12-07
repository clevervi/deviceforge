import {
  Activity,
  FileText,
  HardDrive,
  Info,
  LayoutDashboard,
  Settings,
  Smartphone,
  Wrench,
  Zap,
} from "lucide-react";
import { useEffect, useState } from "react";
import { NavLink } from "react-router-dom";
import { useI18n, type MessageKey } from "../../i18n";
import { api } from "../../services/api";

const NAV: Array<{ to: string; label: MessageKey; icon: typeof LayoutDashboard; end?: boolean }> = [
  { to: "/", label: "nav.dashboard", icon: LayoutDashboard, end: true },
  { to: "/devices", label: "nav.devices", icon: Smartphone },
  { to: "/operations", label: "nav.operations", icon: Wrench },
  { to: "/firmware", label: "nav.firmware", icon: HardDrive },
  { to: "/activity", label: "nav.activity", icon: Activity },
  { to: "/reports", label: "nav.reports", icon: FileText },
  { to: "/settings", label: "nav.settings", icon: Settings },
  { to: "/about", label: "nav.about", icon: Info },
];

export function Sidebar() {
  const { t } = useI18n();
  const [version, setVersion] = useState("0.1.0");

  useEffect(() => {
    void api
      .getAppVersion()
      .then(setVersion)
      .catch(() => undefined);
  }, []);

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">
          <Zap size={22} />
        </div>
        <div className="brand-copy">
          <strong>DeviceForge</strong>
          <span>{t("sidebar.tagline")}</span>
        </div>
      </div>

      <nav className="nav" aria-label="Primary">
        {NAV.map(({ to, label, icon: Icon, end }) => (
          <NavLink
            key={to}
            to={to}
            end={end}
            className={({ isActive }) =>
              `nav-item ${isActive ? "nav-item-active" : ""}`
            }
          >
            <Icon size={18} />
            <span>{t(label)}</span>
          </NavLink>
        ))}
      </nav>

      <div className="sidebar-footer">
        <div className="sidebar-status">
          <span className="status-dot" />
          {t("settings.offline")}
        </div>
        <span className="sidebar-version">v{version}</span>
      </div>
    </aside>
  );
}
