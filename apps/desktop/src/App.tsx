import { useEffect } from "react";
import { HashRouter, Navigate, Route, Routes } from "react-router-dom";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { confirm } from "@tauri-apps/plugin-dialog";
import { AppShell } from "./components/layout/AppShell";
import { useJobsSync } from "./hooks/useJobsSync";
import { I18nProvider, useI18n } from "./i18n";
import { AboutPage } from "./pages/AboutPage";
import { ActivityPage } from "./pages/ActivityPage";
import { DashboardPage } from "./pages/DashboardPage";
import { DeviceDetailsPage } from "./pages/DeviceDetailsPage";
import { DevicesPage } from "./pages/DevicesPage";
import { FirmwarePage } from "./pages/FirmwarePage";
import { OperationsPage } from "./pages/OperationsPage";
import { ReportsPage } from "./pages/ReportsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { useAppStore } from "./stores/appStore";
import { useJobsStore } from "./stores/jobsStore";

function CloseGuard() {
  const { t } = useI18n();

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;

    void getCurrentWindow()
      .onCloseRequested(async (event) => {
        const active = useJobsStore
          .getState()
          .jobs.filter(
            (job) => job.status === "running" || job.status === "queued",
          );
        if (active.length === 0) return;

        const proceed = await confirm(t("activity.closeBody", { count: active.length }), {
          title: t("activity.closeTitle"),
          kind: "warning",
          okLabel: t("activity.closeConfirm"),
          cancelLabel: t("common.cancel"),
        }).catch(() => false);
        if (!proceed) event.preventDefault();
      })
      .then((cleanup) => {
        if (mounted) unlisten = cleanup;
        else cleanup();
      })
      .catch(() => {
        // Browser-only preview has no Tauri window bridge.
      });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, [t]);

  return null;
}

function App() {
  const theme = useAppStore((state) => state.theme);
  const language = useAppStore((state) => state.language);
  useJobsSync();

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  return (
    <I18nProvider>
      <CloseGuard />
      <HashRouter>
        <Routes>
          <Route element={<AppShell />}>
            <Route index element={<DashboardPage />} />
            <Route path="devices" element={<DevicesPage />} />
            <Route path="devices/:id" element={<DeviceDetailsPage />} />
            <Route path="operations" element={<OperationsPage />} />
            <Route path="firmware" element={<FirmwarePage />} />
            <Route path="activity" element={<ActivityPage />} />
            <Route path="reports" element={<ReportsPage />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="about" element={<AboutPage />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Route>
        </Routes>
      </HashRouter>
    </I18nProvider>
  );
}

export default App;
