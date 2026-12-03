import { AnimatePresence, motion } from "motion/react";
import { Logo } from "@/components/ui/logo";
import { Notch } from "@/components/ui/notch";
import { adapters, type Adapter } from "@/lib/data/adapters";
import { Clock } from "./clock";
import type { Frame, Script } from "./script";
import { statuses } from "./status";
import { FrameView } from "./view";

const spring = { type: "spring", stiffness: 420, damping: 30 } as const;

export function AgentsPanel({
  adapter,
  script,
  frame,
  run,
  choice,
  isPlaying,
  onSelect,
  onAnswer,
  onHold,
}: {
  adapter: Adapter;
  script: Script;
  frame: Frame;
  run: number;
  choice: string | null;
  isPlaying: boolean;
  onSelect: (identifier: string) => void;
  onAnswer: (choice: string) => void;
  onHold: (isHeld: boolean) => void;
}) {
  const status = statuses[frame.status];
  const group = frame.view.kind === "answer" ? "request" : frame.view.kind;
  const title = frame.title ?? script.title;

  return (
    <Notch>
      <ul className="flex justify-between px-4 pt-4 pb-3">
        {adapters.map((candidate, index) => {
          const isActive = candidate.identifier === adapter.identifier;
          return (
            <motion.li
              key={candidate.identifier}
              initial={{ opacity: 0, scale: 0 }}
              whileInView={{ opacity: 1, scale: 1 }}
              viewport={{ once: true }}
              transition={{ ...spring, delay: index * 0.07 }}
              className="relative"
            >
              <button
                type="button"
                aria-label={`Show ${candidate.name}`}
                aria-pressed={isActive}
                onClick={() => onSelect(candidate.identifier)}
                className={`block rounded-lg p-0.5 hover:-translate-y-0.5 hover:opacity-100 focus-visible:outline-notch-ink ${isActive ? "opacity-100" : "opacity-50"}`}
              >
                <Logo
                  name={candidate.logo}
                  colors={candidate.colors}
                  className="size-7 rounded-md"
                />
              </button>
              {isActive ? (
                <>
                  <motion.span
                    layoutId="agents-tile"
                    transition={spring}
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 rounded-lg border border-notch-ink"
                  />
                  <span
                    aria-hidden="true"
                    className={`absolute -top-0.5 -right-0.5 size-2 rounded-full transition duration-300 ${status.dot}`}
                  />
                </>
              ) : null}
            </motion.li>
          );
        })}
      </ul>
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
            <Logo name={adapter.logo} colors={adapter.colors} className="size-9 rounded-xl" />
            <div className="min-w-0">
              <p className="truncate text-button-small">{title}</p>
              <p className="truncate text-eyebrow text-notch-ink-muted">
                {adapter.name} · <span className="font-mono">{script.branch}</span>
              </p>
            </div>
          </motion.div>
        </AnimatePresence>
        {frame.status === "working" ? (
          <Clock key={run} isRunning={isPlaying} />
        ) : (
          <motion.span
            key={frame.status}
            initial={{ opacity: 0, scale: 0.7 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={spring}
            className={`shrink-0 rounded-md border px-1.5 text-eyebrow ${status.badge}`}
          >
            {status.label}
          </motion.span>
        )}
      </div>
      <div
        onPointerEnter={() => onHold(true)}
        onPointerLeave={() => onHold(false)}
        onFocus={() => onHold(true)}
        onBlur={() => onHold(false)}
        className="h-44 overflow-hidden px-4 pb-3"
      >
        <AnimatePresence mode="wait" initial={false}>
          <motion.div
            key={`${run}-${group}-${title}`}
            initial={{ opacity: 0, y: 10, filter: "blur(4px)" }}
            animate={{ opacity: 1, y: 0, filter: "blur(0px)" }}
            exit={{ opacity: 0, y: -10, filter: "blur(4px)" }}
            transition={{ duration: 0.2 }}
            className="h-full"
          >
            <FrameView
              adapter={adapter}
              script={script}
              frame={frame}
              choice={choice}
              onAnswer={onAnswer}
            />
          </motion.div>
        </AnimatePresence>
      </div>
      <div className="flex h-10 items-center border-t border-notch-line px-4 text-eyebrow text-notch-ink-muted">
        <AnimatePresence mode="wait" initial={false}>
          <motion.p
            key={frame.note}
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.15 }}
            className="truncate"
          >
            {frame.note}
          </motion.p>
        </AnimatePresence>
      </div>
    </Notch>
  );
}
