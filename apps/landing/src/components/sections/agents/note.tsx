import { AnimatePresence, motion } from "motion/react";

type AgentNoteProps = {
  note: string;
};

export function AgentNote({ note }: AgentNoteProps) {
  return (
    <div className="flex h-10 items-center border-t border-notch-line px-4 text-eyebrow text-notch-ink-muted">
      <AnimatePresence mode="wait" initial={false}>
        <motion.p
          key={note}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
          className="truncate"
        >
          {note}
        </motion.p>
      </AnimatePresence>
    </div>
  );
}
