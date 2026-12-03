import { AnimatePresence, motion } from "motion/react";
import { Notch } from "@/components/ui/notch";
import type { Adapter } from "@/lib/data/adapters";
import { AgentHeading } from "./heading";
import { AgentNote } from "./note";
import type { Frame, Script } from "./script";
import { statuses } from "./status";
import { AgentTiles } from "./tiles";
import { FrameView } from "./view";

type AgentsPanelProps = {
  adapter: Adapter;
  script: Script;
  frame: Frame;
  run: number;
  choice: string | null;
  isPlaying: boolean;
  onSelect: (identifier: string) => void;
  onAnswer: (choice: string) => void;
  onHold: (isHeld: boolean) => void;
};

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
}: AgentsPanelProps) {
  const group = frame.view.kind === "answer" ? "request" : frame.view.kind;
  const title = frame.title ?? script.title;

  return (
    <Notch>
      <AgentTiles
        activeIdentifier={adapter.identifier}
        dot={statuses[frame.status].dot}
        onSelect={onSelect}
      />
      <AgentHeading
        adapter={adapter}
        title={title}
        branch={script.branch}
        status={frame.status}
        run={run}
        isPlaying={isPlaying}
      />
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
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -10 }}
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
      <AgentNote note={frame.note} />
    </Notch>
  );
}
