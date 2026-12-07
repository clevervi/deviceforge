import { Activity, Ban } from "lucide-react";
import { Link } from "react-router-dom";
import { useI18n } from "../../i18n";
import { useJobsStore } from "../../stores/jobsStore";
import { ProgressBar } from "../ui/ProgressBar";

export function JobDock() {
  const { t } = useI18n();
  const jobs = useJobsStore((state) => state.jobs);
  const cancel = useJobsStore((state) => state.cancel);
  const active = jobs.find(
    (job) => job.status === "running" || job.status === "queued",
  );

  if (!active) return null;

  return (
    <div className="job-dock">
      <div className="job-dock-icon">
        <Activity size={18} />
      </div>
      <div className="job-dock-body">
        <div className="job-dock-title">
          <strong>{active.title}</strong>
          <span>{active.phase ?? t("jobs.running")}</span>
        </div>
        <ProgressBar value={active.progress} />
      </div>
      <div className="job-dock-actions">
        {active.cancellable && (
          <button
            type="button"
            className="icon-button"
            title={t("activity.cancel")}
            onClick={() => void cancel(active.id)}
          >
            <Ban size={16} />
          </button>
        )}
        <Link to="/activity" className="btn btn-ghost btn-small">
          {t("nav.activity")}
        </Link>
      </div>
    </div>
  );
}
