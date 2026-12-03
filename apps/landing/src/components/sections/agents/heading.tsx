import { AnimatePresence, motion } from "motion/react";
import { Logo } from "@/components/ui/logo";
import type { Adapter } from "@/lib/data/adapters";
import { Clock } from "./clock";
import type { Frame } from "./script";
import { spring } from "./spring";
import { statuses } from "./status";

type AgentHeadingProps = {
  adapter: Adapter;
  title: string;
  branch: string;
  status: Frame["status"];
  run: number;
  isPlaying: boolean;
};

export function AgentHeading({
  adapter,
  title,
  branch,
  status,
  run,
  isPlaying,
}: AgentHeadingProps) {
  const { label, badge } = statuses[status];

  return (
    <div className="flex h-15 items-center gap-3 border-t border-notch-line px-4">
      <AnimatePresence mode="wait" initial={false}>
        <motion.div
          key={title}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: -10 }}
          transition={{ duration: 0.18 }}
          className="flex min-w-0 flex-1 items-center gap-3"
        >
          <Logo
            name={adapter.name}
            logo={adapter.logo}
            colors={adapter.colors}
            picture={adapter.picture}
            className="size-9 rounded-xl"
          />
          <div className="min-w-0">
            <p className="truncate text-button-small">{title}</p>
            <p className="truncate text-eyebrow text-notch-ink-muted">
              {adapter.name} · <span className="font-mono">{branch}</span>
            </p>
          </div>
        </motion.div>
      </AnimatePresence>
      {status === "working" ? (
        <Clock key={run} isRunning={isPlaying} />
      ) : (
        <motion.span
          key={status}
          initial={{ opacity: 0, scale: 0.7 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={spring}
          className={`shrink-0 rounded-md border px-1.5 text-eyebrow ${badge}`}
        >
          {label}
        </motion.span>
      )}
    </div>
  );
}
