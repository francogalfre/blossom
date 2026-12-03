import { motion } from "motion/react";
import { CheckIcon } from "./check";

type RequestConfirmationProps = {
  answer: string;
  agentName: string;
  nextAgentName: string;
};

export function RequestConfirmation({
  answer,
  agentName,
  nextAgentName,
}: RequestConfirmationProps) {
  return (
    <motion.div
      role="status"
      initial={{ opacity: 0, scale: 0.92 }}
      animate={{ opacity: 1, scale: 1 }}
      exit={{ opacity: 0 }}
      transition={{ duration: 0.25 }}
      className="flex h-33 flex-col items-center justify-center gap-2 text-center"
    >
      <CheckIcon />
      <p className="text-button-small">{answer}</p>
      <p className="text-eyebrow text-notch-ink-muted">
        Sent to {agentName}. Next up, {nextAgentName}.
      </p>
    </motion.div>
  );
}
