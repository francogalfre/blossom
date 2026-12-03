import type { Status } from "./script";

export const statuses: Readonly<Record<Status, { label: string; badge: string; dot: string }>> = {
  working: { label: "Working", badge: "border-notch-line text-notch-ink-muted", dot: "opacity-0" },
  waiting: { label: "Needs you", badge: "border-sun-500/50 text-sun-500", dot: "bg-sun-500" },
  done: { label: "Done", badge: "border-mint-500/50 text-mint-500", dot: "bg-mint-500" },
  failed: { label: "Failed", badge: "border-ember-500/50 text-ember-500", dot: "bg-ember-500" },
};
