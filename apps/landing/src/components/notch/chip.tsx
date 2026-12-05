import type { Status } from "./status";

const chips: Record<Status, { label: string; className: string }> = {
  needs: { label: "Needs you", className: "border-attention/60 text-attention" },
  done: { label: "Done", className: "border-success/50 text-success" },
  failed: { label: "Failed", className: "border-failure/50 text-failure" },
  working: { label: "Working", className: "border-notch-line text-white/60" },
};

export function Chip({ status }: { status: Status }) {
  const chip = chips[status];
  return (
    <span
      className={`shrink-0 rounded-tile border px-1.5 py-px text-product-small font-medium ${chip.className}`}
    >
      {chip.label}
    </span>
  );
}
