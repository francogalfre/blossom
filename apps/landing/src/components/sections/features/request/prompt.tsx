import { motion } from "motion/react";
import { AgentIcon } from "@/components/ui/agent";
import { RequestDiff } from "./diff";
import type { Position, Request } from "./list";

type RequestPromptProps = {
  request: Request;
  onAnswer: (position: Position) => void;
};

export function RequestPrompt({ request, onAnswer }: RequestPromptProps) {
  return (
    <motion.div
      initial={{ opacity: 0, x: 24 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, x: -24 }}
      transition={{ duration: 0.25 }}
      className="flex flex-col gap-3"
    >
      <div className="flex items-center gap-3">
        <AgentIcon identifier={request.agent} className="size-9 rounded-xl" />
        <div className="min-w-0">
          <p className="text-button-small">
            {request.agentName} {request.title}
          </p>
          <p className="truncate text-eyebrow text-notch-ink-muted">{request.detail}</p>
        </div>
      </div>
      {request.changes === undefined ? (
        <p
          className={`rounded-lg bg-notch-raised px-3 py-2 text-body-small ${request.isCommand ? "font-mono" : ""}`}
        >
          {request.prompt}
        </p>
      ) : (
        <RequestDiff file={request.prompt} changes={request.changes} />
      )}
      <div className="grid grid-cols-2 gap-2">
        {request.choices.map((choice, choiceIndex) => {
          const isFirst = choiceIndex === 0;

          return (
            <button
              key={choice}
              type="button"
              onClick={() => onAnswer(isFirst ? 0 : 1)}
              className={`relative flex h-9 items-center justify-center gap-2 rounded-lg after:absolute after:-inset-y-1 after:inset-x-0 text-button-small focus-visible:outline-2 focus-visible:outline-notch-ink ${isFirst ? "bg-notch-ink text-black hover:bg-notch-ink-muted" : "bg-notch-raised hover:bg-notch-line"}`}
            >
              {choice}
              <span
                className={`rounded-sm border px-1.5 font-mono text-eyebrow-small ${isFirst ? "border-black/30 text-black/60" : "border-notch-line text-notch-ink-muted"}`}
              >
                {isFirst ? "A" : "D"}
              </span>
            </button>
          );
        })}
      </div>
    </motion.div>
  );
}
