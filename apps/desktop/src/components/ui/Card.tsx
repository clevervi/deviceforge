import type { ReactNode } from "react";

interface CardProps {
  title?: string;
  subtitle?: string;
  icon?: ReactNode;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
  padded?: boolean;
}

export function Card({
  title,
  subtitle,
  icon,
  actions,
  children,
  className = "",
  padded = true,
}: CardProps) {
  const hasHeader = Boolean(title || subtitle || icon || actions);
  return (
    <section className={`card ${padded ? "card-padded" : ""} ${className}`.trim()}>
      {hasHeader && (
        <div className="card-header">
          <div className="card-heading">
            {icon && <span className="card-icon">{icon}</span>}
            <div>
              {title && <h2>{title}</h2>}
              {subtitle && <p>{subtitle}</p>}
            </div>
          </div>
          {actions && <div className="card-actions">{actions}</div>}
        </div>
      )}
      <div className="card-body">{children}</div>
    </section>
  );
}
