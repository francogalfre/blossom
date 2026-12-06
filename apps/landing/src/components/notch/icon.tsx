import { Check, X } from "lucide-react";
import type { Status } from "./status";

export function StatusIcon({ status }: { status: Status }) {
  if (status === "done") {
    return (
      <Check aria-hidden="true" className="size-3.5 shrink-0 text-success" strokeWidth={2.5} />
    );
  }
  if (status === "failed") {
    return <X aria-hidden="true" className="size-3.5 shrink-0 text-failure" strokeWidth={2.5} />;
  }
  if (status === "needs") {
    return (
      <span aria-hidden="true" className="grid size-3.5 shrink-0 place-items-center">
        <span className="size-2 rounded-full bg-attention" />
      </span>
    );
  }
  return (
    <span
      aria-hidden="true"
      className="size-3.5 shrink-0 animate-spin rounded-full border-2 border-white/20 border-t-white"
    />
  );
}
