import { motion } from "motion/react";
import { Mark } from "./mark";
import type { Step } from "./script";

type StepsProps = {
  steps: readonly Step[];
  finished: number;
  subagents: number | undefined;
};

export function Steps({ steps, finished, subagents }: StepsProps) {
  return (
    <div className="flex h-full flex-col justify-between gap-2">
      <ol className="flex flex-col gap-2">
        {steps.slice(0, finished + 1).map((step, stepIndex) => {
          const isFinished = stepIndex < finished;

          return (
            <motion.li
              key={stepIndex}
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              className="flex items-center gap-2.5"
            >
              <Mark progress={isFinished ? "done" : "running"} />
              <span
                className={`min-w-0 flex-1 truncate transition-colors duration-300 ${isFinished ? "text-notch-ink-muted" : "text-notch-ink"}`}
              >
                {step.label}
              </span>
              <span className="text-eyebrow text-notch-ink-muted tabular-nums">
                {isFinished ? step.time : "now"}
              </span>
            </motion.li>
          );
        })}
      </ol>
      {subagents === undefined ? null : (
        <motion.p
          initial={{ opacity: 0, scale: 0.9 }}
          animate={{ opacity: 1, scale: 1 }}
          className="self-start rounded-md border border-notch-line px-2 py-0.5 text-eyebrow text-notch-ink-muted"
        >
          {subagents === 1 ? "1 subagent running" : `${subagents} subagents running`}
        </motion.p>
      )}
    </div>
  );
}
