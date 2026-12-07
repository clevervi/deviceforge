import type { ReactNode } from "react";

export type StatusTone = "success" | "warning" | "danger" | "info" | "neutral";

interface StatusPillProps {
  tone?: StatusTone;
  children: ReactNode;
  dot?: boolean;
}

export function StatusPill({ tone = "neutral", children, dot = true }: StatusPillProps) {
  return (
    <span className={`status-pill status-${tone}`}>
      {dot && <span className="status-dot" />}
      {children}
    </span>
  );
}
