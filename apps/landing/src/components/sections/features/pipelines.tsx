"use client";

import { AnimatePresence, motion, useInView, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Notch } from "@/components/ui/notch";
import { AgentIcon } from "@/components/ui/agent";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";

const stages = ["Build", "Test", "Package", "Deploy"];
const failingStageIndex = 2;
const stageMilliseconds = 1000;

type StageStatus = "done" | "failed" | "running" | "pending";

export function PipelinesDemo() {
  const containerReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(containerReference, { once: true, amount: 0.5 });
  const shouldReduceMotion = useReducedMotion();
  const [runNumber, setRunNumber] = useState(0);
  const [finishedCount, setFinishedCount] = useState(0);
  const willFail = runNumber % 2 === 1;
  const isFailed = willFail && finishedCount > failingStageIndex;
  const isFinished = isFailed || finishedCount >= stages.length;

  useEffect(() => {
    if (!isInView || isFinished) return;
    const timer = setTimeout(() => setFinishedCount((current) => current + 1), stageMilliseconds);
    return () => clearTimeout(timer);
  }, [isInView, isFinished, finishedCount]);

  const statusOf = (stageIndex: number): StageStatus => {
    if (stageIndex < finishedCount) {
      return willFail && stageIndex === failingStageIndex ? "failed" : "done";
    }
    return stageIndex === finishedCount && isInView && !isFinished ? "running" : "pending";
  };

  const restart = () => {
    setFinishedCount(0);
    setRunNumber((current) => current + 1);
  };

  const result = isFailed ? `failed at ${stages[failingStageIndex]}` : "passed";

  return (
    <div ref={containerReference} role="group" aria-label="Pipeline run demo">
      <Notch>
        <NotchHeader label="Pipelines" />
        <div className="flex flex-col gap-5 px-5 pt-2 pb-5">
          <div className="flex items-center gap-3">
            <AgentIcon identifier="actions" className="size-9 rounded-xl" />
            <div className="min-w-0">
              <p className="text-button-small">GitHub Actions</p>
              <p className="font-mono text-eyebrow text-notch-ink-muted">main</p>
            </div>
            <button
              type="button"
              onClick={restart}
              className="ml-auto h-8 shrink-0 rounded-lg bg-notch-raised px-3 text-eyebrow whitespace-nowrap hover:bg-notch-line focus-visible:outline-2 focus-visible:outline-notch-ink"
            >
              Run again
            </button>
          </div>
          <ol className="grid grid-cols-4 gap-1.5">
            {stages.map((stage, stageIndex) => {
              const status = statusOf(stageIndex);
              return (
                <li key={stage} className="flex flex-col gap-1.5">
                  <span className="block h-1.5 overflow-hidden rounded-full bg-notch-raised">
                    <motion.span
                      key={`${runNumber}-${stage}`}
                      initial={{ scaleX: 0 }}
                      animate={{ scaleX: status === "pending" ? 0 : 1 }}
                      transition={{
                        duration: shouldReduceMotion
                          ? 0
                          : status === "running"
                            ? stageMilliseconds / 1000
                            : 0.2,
                        ease: "linear",
                      }}
                      className={`block size-full origin-left rounded-full transition-colors duration-300 ${status === "failed" ? "bg-ember-500" : "bg-notch-ink"}`}
                    />
                  </span>
                  <span
                    className={`font-mono text-eyebrow-small transition-colors duration-300 ${status === "pending" ? "text-notch-ink-muted" : "text-notch-ink"}`}
                  >
                    {stage}
                    <span className="sr-only"> {status}</span>
                  </span>
                </li>
              );
            })}
          </ol>
        </div>
        <NotchFooter>
          <span>{isFinished ? "Run ended" : "Running"}</span>
          <span className="font-mono">main</span>
        </NotchFooter>
      </Notch>
      <div className="mt-4 flex h-9 justify-center" aria-live="polite">
        <AnimatePresence mode="wait">
          {isFinished ? (
            <motion.p
              key={`toast-${runNumber}`}
              initial={{ opacity: 0, y: shouldReduceMotion ? 0 : -12 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.25 }}
              className="flex items-center gap-2 rounded-full bg-notch px-4 py-2 text-button-small text-notch-ink"
            >
              <span
                aria-hidden="true"
                className={`size-2 rounded-full ${isFailed ? "bg-ember-500" : "bg-mint-500"}`}
              />
              main {result}
            </motion.p>
          ) : null}
        </AnimatePresence>
      </div>
    </div>
  );
}
