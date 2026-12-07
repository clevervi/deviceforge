import { Loader2 } from "lucide-react";

export function Spinner({ label }: { label?: string }) {
  return (
    <span className="spinner">
      <Loader2 size={17} className="spin" />
      {label && <span>{label}</span>}
    </span>
  );
}
