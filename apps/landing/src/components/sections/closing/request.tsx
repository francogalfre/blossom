import { motion } from "motion/react";

export function IslandRequest() {
  return (
    <motion.div
      initial={{ opacity: 0 }}
      animate={{ opacity: 1, transition: { duration: 0.6, delay: 0.35 } }}
      exit={{ opacity: 0, transition: { duration: 0.25 } }}
      className="flex flex-col gap-2 px-4"
    >
      <p className="rounded-lg bg-notch-raised px-3 py-1.5 font-mono">bun run test</p>
      <div className="grid grid-cols-2 gap-2 text-center text-button-small">
        <span className="rounded-lg bg-notch-ink py-1.5 text-black">Allow</span>
        <span className="rounded-lg bg-notch-raised py-1.5">Reject</span>
      </div>
    </motion.div>
  );
}
