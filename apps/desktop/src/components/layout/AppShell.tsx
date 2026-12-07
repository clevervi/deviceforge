import { Outlet } from "react-router-dom";
import { JobDock } from "./JobDock";
import { Sidebar } from "./Sidebar";
import { Topbar } from "./Topbar";

export function AppShell() {
  return (
    <div className="app-shell">
      <Sidebar />
      <div className="app-main">
        <Topbar />
        <main className="page">
          <Outlet />
        </main>
      </div>
      <JobDock />
    </div>
  );
}
