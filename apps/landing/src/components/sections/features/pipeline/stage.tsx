import { motion } from "motion/react";

export type StageStatus = "done" | "failed" | "running" | "pending";

type PipelineStageProps = {
  name: string;
  status: StageStatus;
  durationInSeconds: number;
};

export function PipelineStage({ name, status, durationInSeconds }: PipelineStageProps) {
  const isPending = status === "pending";

  return (
    <li className="flex flex-col gap-1.5">
      <span className="block h-1.5 overflow-hidden rounded-full bg-notch-raised">
        <motion.span
          initial={{ scaleX: 0 }}
          animate={{ scaleX: isPending ? 0 : 1 }}
          transition={{ duration: durationInSeconds, ease: "linear" }}
          className={`block size-full origin-left rounded-full transition-colors duration-300 ${status === "failed" ? "bg-ember-500" : "bg-notch-ink"}`}
        />
      </span>
      <span
        className={`font-mono text-eyebrow-small transition-colors duration-300 ${isPending ? "text-notch-ink-muted" : "text-notch-ink"}`}
      >
        {name}
        <span className="sr-only"> {status}</span>
      </span>
    </li>
  );
}
