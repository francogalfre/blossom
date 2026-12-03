import { AnimatePresence, motion } from "motion/react";
import { Mark } from "./mark";
import type { Request } from "./script";

const buttons = [
  "bg-notch-ink text-black hover:opacity-85",
  "bg-notch-raised text-notch-ink hover:bg-notch-line",
];

type PermissionProps = {
  request: Request;
  reply: string | null;
  onAnswer: (choice: string) => void;
};

export function Permission({ request, reply, onAnswer }: PermissionProps) {
  const choices = Object.keys(request.replies);

  return (
    <div className="flex h-full flex-col justify-center gap-3">
      <p className="text-button-small">{request.title}</p>
      <p className="truncate rounded-lg border border-notch-line bg-notch-raised px-3 py-2.5 font-mono">
        {request.subject}
      </p>
      <div className="h-9">
        <AnimatePresence mode="wait" initial={false}>
          {reply === null ? (
            <motion.div
              key="choices"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0, scale: 0.96 }}
              transition={{ duration: 0.18 }}
              className="flex gap-2"
            >
              {choices.map((choice, choiceIndex) => (
                <button
                  key={choice}
                  type="button"
                  onClick={() => onAnswer(choice)}
                  className={`relative h-9 flex-1 rounded-lg after:absolute after:inset-x-0 after:-inset-y-1 text-button-small focus-visible:outline-notch-ink active:scale-97 ${buttons[choiceIndex] ?? ""}`}
                >
                  {choice}
                </button>
              ))}
            </motion.div>
          ) : (
            <motion.p
              key="reply"
              role="status"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.2 }}
              className="flex h-9 items-center justify-center gap-2 text-button-small"
            >
              <Mark progress={reply === "Rejected" ? "failed" : "done"} />
              {reply}
            </motion.p>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}
