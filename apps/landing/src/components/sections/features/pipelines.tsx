"use client";

import { AnimatePresence, useInView } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { AgentIcon } from "@/components/ui/agent";
import { Notch } from "@/components/ui/notch";
import { usePrefersReducedMotion } from "@/lib/motion";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { PipelineStage, type StageStatus } from "./pipeline/stage";
import { PipelineToast } from "./pipeline/toast";

const stages = ["Build", "Test", "Package", "Deploy"];
const failingStageIndex = 2;
const stageDurationInSeconds = 1;
const settleDurationInSeconds = 0.2;

export function PipelinesDemo() {
  const containerReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(containerReference, { once: true, amount: 0.5 });
  const prefersReducedMotion = usePrefersReducedMotion();
  const [runNumber, setRunNumber] = useState(0);
  const [finishedCount, setFinishedCount] = useState(0);
  const willFail = runNumber % 2 === 1;
  const isFailed = willFail && finishedCount > failingStageIndex;
  const isFinished = isFailed || finishedCount >= stages.length;
  const result = isFailed ? `failed at ${stages[failingStageIndex]}` : "passed";

  useEffect(() => {
    if (!isInView || isFinished) {
      return;
    }

    const timer = setTimeout(
      () => setFinishedCount((current) => current + 1),
      stageDurationInSeconds * 1000,
    );

    return () => clearTimeout(timer);
  }, [isInView, isFinished, finishedCount]);

  function statusOf(stageIndex: number): StageStatus {
    if (stageIndex < finishedCount) {
      return willFail && stageIndex === failingStageIndex ? "failed" : "done";
    }

    if (stageIndex === finishedCount && isInView && !isFinished) {
      return "running";
    }

    return "pending";
  }

  function durationOf(status: StageStatus): number {
    if (prefersReducedMotion) {
      return 0;
    }

    return status === "running" ? stageDurationInSeconds : settleDurationInSeconds;
  }

  function restart() {
    setFinishedCount(0);
    setRunNumber((current) => current + 1);
  }

  return (
    <div ref={containerReference} role="group" aria-label="Pipeline run demo">
      <Notch>
        <NotchHeader label="Pipelines" />
        <div className="flex flex-col gap-5 px-4 pt-2 pb-5 sm:px-5">
          <div className="flex items-center gap-3">
            <AgentIcon identifier="actions" className="size-9 rounded-xl" />
            <div className="min-w-0">
              <p className="text-button-small">GitHub Actions</p>
              <p className="font-mono text-eyebrow text-notch-ink-muted">main</p>
            </div>
            <button
              type="button"
              onClick={restart}
              className="relative ml-auto h-8 shrink-0 rounded-lg bg-notch-raised px-3 text-eyebrow whitespace-nowrap after:absolute after:inset-x-0 after:-inset-y-1.5 hover:bg-notch-line focus-visible:outline-2 focus-visible:outline-notch-ink"
            >
              Run again
            </button>
          </div>
          <ol className="grid grid-cols-4 gap-1.5">
            {stages.map((stage, stageIndex) => {
              const status = statusOf(stageIndex);

              return (
                <PipelineStage
                  key={`${runNumber}-${stage}`}
                  name={stage}
                  status={status}
                  durationInSeconds={durationOf(status)}
                />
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
            <PipelineToast key={runNumber} isFailed={isFailed} message={`main ${result}`} />
          ) : null}
        </AnimatePresence>
      </div>
    </div>
  );
}
