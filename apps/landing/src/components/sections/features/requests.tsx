"use client";

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useEffect, useState } from "react";
import { Notch } from "@/components/ui/notch";
import { AgentIcon } from "@/components/ui/agent";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { Keycap } from "./keycap";

type Request = {
  agent: string;
  agentName: string;
  title: string;
  detail: string;
  prompt: string;
  isCommand: boolean;
  choices: readonly [string, string];
  answers: readonly [string, string];
};

const requests: readonly [Request, Request] = [
  {
    agent: "claude",
    agentName: "Claude Code",
    title: "needs permission",
    detail: "To run a command in your project",
    prompt: "Run the test suite",
    isCommand: true,
    choices: ["Allow", "Reject"],
    answers: ["Allowed", "Rejected"],
  },
  {
    agent: "codex",
    agentName: "Codex",
    title: "has a question",
    detail: "Pick one to continue",
    prompt: "Which database do I use?",
    isCommand: false,
    choices: ["Postgres", "SQLite"],
    answers: ["Postgres", "SQLite"],
  },
];

const confirmationMilliseconds = 1100;

function Check() {
  return (
    <svg viewBox="0 0 16 16" fill="none" className="size-5 text-mint-500" aria-hidden="true">
      <circle cx="8" cy="8" r="7" stroke="currentColor" strokeWidth="1.5" />
      <path
        d="m5 8.3 2 2 4-4.4"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function RequestsDemo() {
  const [index, setIndex] = useState<0 | 1>(0);
  const [answerIndex, setAnswerIndex] = useState<0 | 1 | null>(null);
  const [isActive, setIsActive] = useState(false);
  const shouldReduceMotion = useReducedMotion();
  const request = requests[index];
  const other = requests[index === 0 ? 1 : 0];
  const offset = shouldReduceMotion ? 0 : 24;

  useEffect(() => {
    if (answerIndex === null) return;
    const timer = setTimeout(() => {
      setAnswerIndex(null);
      setIndex((current) => (current === 0 ? 1 : 0));
    }, confirmationMilliseconds);
    return () => clearTimeout(timer);
  }, [answerIndex]);

  useEffect(() => {
    if (!isActive) return;
    const onKeyDown = (event: KeyboardEvent) => {
      const key = event.key.toLowerCase();
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      if (key === "a") setAnswerIndex((current) => current ?? 0);
      if (key === "d") setAnswerIndex((current) => current ?? 1);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [isActive]);

  return (
    <div
      role="group"
      aria-label="Permission request demo"
      onPointerEnter={() => setIsActive(true)}
      onPointerLeave={() => setIsActive(false)}
      onFocus={() => setIsActive(true)}
      onBlur={() => setIsActive(false)}
    >
      <Notch>
        <NotchHeader label={`Request ${index + 1} of ${requests.length}`} />
        <div className="h-44 overflow-hidden px-5 pt-2">
          <AnimatePresence mode="wait" initial={false}>
            {answerIndex === null ? (
              <motion.div
                key={`request-${index}`}
                initial={{ opacity: 0, x: offset }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0, x: -offset }}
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
                <p
                  className={`rounded-lg bg-notch-raised px-3 py-2 ${request.isCommand ? "font-mono text-body-small" : "text-body-small"}`}
                >
                  {request.prompt}
                </p>
                <div className="grid grid-cols-2 gap-2">
                  {request.choices.map((choice, choiceIndex) => (
                    <button
                      key={choice}
                      type="button"
                      onClick={() => setAnswerIndex(choiceIndex === 0 ? 0 : 1)}
                      className={`flex h-9 items-center justify-center gap-2 rounded-lg text-button-small focus-visible:outline-2 focus-visible:outline-notch-ink ${choiceIndex === 0 ? "bg-notch-ink text-black hover:bg-notch-ink-muted" : "bg-notch-raised hover:bg-notch-line"}`}
                    >
                      {choice}
                      <span
                        className={`rounded-sm border px-1.5 font-mono text-eyebrow-small ${choiceIndex === 0 ? "border-black/30 text-black/60" : "border-notch-line text-notch-ink-muted"}`}
                      >
                        {choiceIndex === 0 ? "A" : "D"}
                      </span>
                    </button>
                  ))}
                </div>
              </motion.div>
            ) : (
              <motion.div
                key={`answer-${index}`}
                role="status"
                initial={{ opacity: 0, scale: shouldReduceMotion ? 1 : 0.92 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.25 }}
                className="flex h-33 flex-col items-center justify-center gap-2 text-center"
              >
                <Check />
                <p className="text-button-small">{request.answers[answerIndex]}</p>
                <p className="text-eyebrow text-notch-ink-muted">
                  Sent to {request.agentName}. Next up, {other.agentName}.
                </p>
              </motion.div>
            )}
          </AnimatePresence>
        </div>
        <NotchFooter>
          <span className="flex min-w-0 items-center gap-2">
            <AgentIcon identifier={other.agent} className="size-5 shrink-0 rounded-md" />
            <span className="truncate">{other.agentName} is also waiting</span>
          </span>
          <button
            type="button"
            aria-label={`Show the request of ${other.agentName}`}
            onClick={() => answerIndex === null && setIndex((current) => (current === 0 ? 1 : 0))}
            className="rounded-sm hover:bg-notch-raised focus-visible:outline-2 focus-visible:outline-notch-ink"
          >
            <Keycap>Tab</Keycap>
          </button>
        </NotchFooter>
      </Notch>
    </div>
  );
}
