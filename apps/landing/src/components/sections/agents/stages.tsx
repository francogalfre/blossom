import { motion } from "motion/react";
import { Mark, type Progress } from "./mark";
import type { Status, Step } from "./script";

const fills: Readonly<Record<Progress, string>> = {
  done: "scale-x-100 bg-mint-500",
  failed: "scale-x-100 bg-ember-500",
  running: "scale-x-50 animate-blink bg-notch-ink",
  pending: "scale-x-0 bg-notch-ink",
};

type StagesProps = {
  stages: readonly Step[];
  finished: number;
  status: Status;
};

export function Stages({ stages, finished, status }: StagesProps) {
  function progressOf(stageIndex: number): Progress {
    if (stageIndex < finished) {
      return "done";
    }

    if (stageIndex > finished) {
      return "pending";
    }

    return status === "failed" ? "failed" : "running";
  }

  return (
    <div className="flex h-full flex-col justify-center gap-4">
      <div aria-hidden="true" className="grid grid-cols-3 gap-1.5">
        {stages.map((stage, stageIndex) => (
          <span key={stage.label} className="h-1.5 overflow-hidden rounded-full bg-notch-raised">
            <span
              className={`block size-full origin-left rounded-full transition duration-700 ${fills[progressOf(stageIndex)]}`}
            />
          </span>
        ))}
      </div>
      <ol className="flex flex-col gap-2.5">
        {stages.map((stage, stageIndex) => {
          const progress = progressOf(stageIndex);

          return (
            <motion.li
              key={stage.label}
              initial={{ opacity: 0, x: -8 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ delay: stageIndex * 0.06 }}
              className="flex items-center gap-2.5"
            >
              <Mark progress={progress} />
              <span
                className={`flex-1 font-mono transition-colors duration-300 ${progress === "pending" ? "text-notch-ink-muted" : "text-notch-ink"}`}
              >
                {stage.label}
                <span className="sr-only"> {progress}</span>
              </span>
              <span className="text-eyebrow text-notch-ink-muted tabular-nums">
                {progress === "done" ? stage.time : null}
              </span>
            </motion.li>
          );
        })}
      </ol>
    </div>
  );
}
