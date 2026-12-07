import { Ban, ChevronDown, Clock, Smartphone } from "lucide-react";
import { useState } from "react";
import { useI18n } from "../../i18n";
import { formatDate, formatElapsed } from "../../services/format";
import type { JobView } from "../../services/types";
import { useJobsStore } from "../../stores/jobsStore";
import { ProgressBar } from "../ui/ProgressBar";
import { StatusPill, type StatusTone } from "../ui/StatusPill";

function toneFor(status: JobView["status"]): StatusTone {
  switch (status) {
    case "succeeded":
      return "success";
    case "failed":
      return "danger";
    case "cancelled":
      return "warning";
    case "running":
      return "info";
    default:
      return "neutral";
  }
}

export function JobCard({ job }: { job: JobView }) {
  const { t } = useI18n();
  const cancel = useJobsStore((state) => state.cancel);
  const [cancelling, setCancelling] = useState(false);
  const active = job.status === "running" || job.status === "queued";

  const requestCancel = async () => {
    setCancelling(true);
    try {
      await cancel(job.id);
    } finally {
      setCancelling(false);
    }
  };

  return (
    <article className={`job-card job-${job.status}`}>
      <div className="job-card-header">
        <div>
          <div className="job-title">
            <strong>{job.title}</strong>
            <StatusPill tone={toneFor(job.status)}>
              {t(`jobs.${job.status}` as "jobs.running")}
            </StatusPill>
          </div>
          <div className="job-meta">
            <span>
              <Smartphone size={13} /> {job.device}
            </span>
            <span>
              <Clock size={13} /> {formatDate(job.created_at)}
            </span>
            {job.started_at && (
              <span>{formatElapsed(job.started_at, job.finished_at)}</span>
            )}
          </div>
        </div>
        {active && job.cancellable && (
          <button
            type="button"
            className="btn btn-ghost btn-small"
            onClick={requestCancel}
            disabled={cancelling}
          >
            <Ban size={14} />
            {cancelling ? t("activity.cancelRequested") : t("activity.cancel")}
          </button>
        )}
      </div>

      <div className="job-progress">
        <div className="job-progress-label">
          <span>{job.phase ?? t(`jobs.${job.status}` as "jobs.running")}</span>
          {job.progress !== null && <span>{job.progress.toFixed(0)}%</span>}
        </div>
        <ProgressBar value={job.progress} />
      </div>

      {job.error && (
        <div className="job-error" role="alert">
          {job.error}
        </div>
      )}

      {(job.logs.length > 0 || job.result !== null) && (
        <details className="job-details">
          <summary>
            <ChevronDown size={14} /> {t("activity.logs")}
          </summary>
          {job.logs.length > 0 && (
            <pre className="job-logs">{job.logs.join("\n")}</pre>
          )}
          {job.result !== null && (
            <pre className="job-result">
              {JSON.stringify(job.result, null, 2)}
            </pre>
          )}
        </details>
      )}
    </article>
  );
}
