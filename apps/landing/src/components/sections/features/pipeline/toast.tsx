import { motion } from "motion/react";

type PipelineToastProps = {
  isFailed: boolean;
  message: string;
};

export function PipelineToast({ isFailed, message }: PipelineToastProps) {
  return (
    <motion.p
      initial={{ opacity: 0, y: -12 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.25 }}
      className="flex items-center gap-2 rounded-full bg-notch px-4 py-2 text-button-small text-notch-ink"
    >
      <span
        aria-hidden="true"
        className={`size-2 rounded-full ${isFailed ? "bg-ember-500" : "bg-mint-500"}`}
      />
      {message}
    </motion.p>
  );
}
