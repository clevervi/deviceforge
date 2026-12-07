export function ProgressBar({ value }: { value: number | null }) {
  const bounded = value === null ? null : Math.max(0, Math.min(100, value));
  return (
    <div
      className={`progress ${bounded === null ? "progress-indeterminate" : ""}`}
      role="progressbar"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={bounded ?? undefined}
    >
      <span style={bounded === null ? undefined : { width: `${bounded}%` }} />
    </div>
  );
}
