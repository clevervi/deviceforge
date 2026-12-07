import { Activity, RefreshCw } from "lucide-react";
import { JobCard } from "../components/jobs/JobCard";
import { EmptyState } from "../components/ui/EmptyState";
import { PageHeader } from "../components/ui/PageHeader";
import { useI18n } from "../i18n";
import { useJobsStore } from "../stores/jobsStore";

export function ActivityPage() {
  const { t } = useI18n();
  const jobs = useJobsStore((state) => state.jobs);
  const load = useJobsStore((state) => state.load);

  return (
    <div className="page-stack">
      <PageHeader
        title={t("activity.title")}
        subtitle={t("activity.subtitle")}
        actions={
          <button type="button" className="btn btn-ghost" onClick={() => void load()}>
            <RefreshCw size={16} />
            {t("common.refresh")}
          </button>
        }
      />

      {jobs.length === 0 ? (
        <EmptyState
          icon={<Activity size={30} />}
          title={t("activity.empty")}
          body={t("activity.emptyBody")}
        />
      ) : (
        <div className="job-list">
          {jobs.map((job) => (
            <JobCard key={job.id} job={job} />
          ))}
        </div>
      )}
    </div>
  );
}
