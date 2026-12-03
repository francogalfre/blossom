import { motion } from "motion/react";

export type Progress = "done" | "failed" | "running" | "pending";

const paths = {
  done: { path: "m4 8.5 2.6 2.6L12 5.5", color: "text-mint-500" },
  failed: { path: "m5 5 6 6m0-6-6 6", color: "text-ember-500" },
};

type MarkProps = {
  progress: Progress;
};

export function Mark({ progress }: MarkProps) {
  if (progress === "running") {
    return (
      <span
        aria-hidden="true"
        className="size-3.5 shrink-0 animate-spin rounded-full border-2 border-notch-line border-t-notch-ink"
      />
    );
  }

  if (progress === "pending") {
    return (
      <span
        aria-hidden="true"
        className="size-3.5 shrink-0 rounded-full border border-notch-line"
      />
    );
  }

  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={`size-3.5 shrink-0 ${paths[progress].color}`}
    >
      <motion.path
        initial={{ pathLength: 0 }}
        animate={{ pathLength: 1 }}
        transition={{ duration: 0.35 }}
        d={paths[progress].path}
      />
    </svg>
  );
}
