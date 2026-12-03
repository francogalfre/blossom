"use client";

import { AnimatePresence, motion, useInView } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { AgentIcon } from "@/components/ui/agent";
import { Notch } from "@/components/ui/notch";
import { usePrefersReducedMotion } from "@/lib/motion";
import { IslandRequest } from "./request";

const phases = {
  working: { title: "Claude Code is working", width: 280, height: 48, duration: 3600 },
  asking: { title: "Claude Code needs permission", width: 340, height: 136, duration: 5000 },
  allowed: { title: "Allowed. Claude Code goes on", width: 300, height: 48, duration: 3200 },
};

type Phase = keyof typeof phases;

const successors: Record<Phase, Phase> = {
  working: "asking",
  asking: "allowed",
  allowed: "working",
};

const ease = [0.32, 0.72, 0, 1] as const;

export function ClosingIsland() {
  const frame = useRef<HTMLDivElement>(null);
  const isInView = useInView(frame, { amount: 0.5 });
  const prefersReducedMotion = usePrefersReducedMotion();
  const [phase, setPhase] = useState<Phase>("working");
  const { title, width, height, duration } = phases[phase];

  useEffect(() => {
    if (!isInView || prefersReducedMotion) {
      return;
    }

    const timer = setTimeout(() => setPhase(successors[phase]), duration);

    return () => clearTimeout(timer);
  }, [isInView, prefersReducedMotion, phase, duration]);

  return (
    <div ref={frame} aria-hidden="true" className="flex h-34 justify-center px-3">
      <motion.div
        initial={false}
        animate={{ width, height }}
        transition={{ duration: 0.9, ease }}
        className="max-w-full"
      >
        <Notch className="h-full max-w-none overflow-hidden text-left">
          <div className="flex h-12 items-center gap-3 px-4">
            <AgentIcon identifier="claude" className="size-6 rounded-md" />
            <AnimatePresence mode="wait" initial={false}>
              <motion.span
                key={phase}
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.35 }}
                className="min-w-0 flex-1 truncate text-button-small"
              >
                {title}
              </motion.span>
            </AnimatePresence>
            <span
              className={`size-2 shrink-0 rounded-full transition-colors duration-700 ${phase === "asking" ? "bg-sun-500" : "bg-mint-500"}`}
            />
          </div>
          <AnimatePresence initial={false}>
            {phase === "asking" ? <IslandRequest /> : null}
          </AnimatePresence>
        </Notch>
      </motion.div>
    </div>
  );
}
