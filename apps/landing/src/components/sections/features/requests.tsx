"use client";

import { AnimatePresence } from "motion/react";
import { useEffect, useState } from "react";
import { AgentIcon } from "@/components/ui/agent";
import { Notch } from "@/components/ui/notch";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { Keycap } from "./keycap";
import { RequestConfirmation } from "./request/confirmation";
import { otherPosition, requests, type Position } from "./request/list";
import { RequestPrompt } from "./request/prompt";
import { useAnswerShortcuts } from "./request/shortcuts";

const confirmationInMilliseconds = 1100;

export function RequestsDemo() {
  const [position, setPosition] = useState<Position>(0);
  const [answer, setAnswer] = useState<Position | null>(null);
  const [isActive, setIsActive] = useState(false);
  const request = requests[position];
  const other = requests[otherPosition(position)];

  useAnswerShortcuts({ isActive, onAnswer: choose });

  useEffect(() => {
    if (answer === null) {
      return;
    }

    const timer = setTimeout(() => {
      setAnswer(null);
      setPosition(otherPosition);
    }, confirmationInMilliseconds);

    return () => clearTimeout(timer);
  }, [answer]);

  function choose(choice: Position) {
    setAnswer((current) => current ?? choice);
  }

  function showOther() {
    if (answer !== null) {
      return;
    }

    setPosition(otherPosition);
  }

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
        <NotchHeader label={`Request ${position + 1} of ${requests.length}`} />
        <div className="h-44 overflow-hidden px-4 pt-2 sm:px-5">
          <AnimatePresence mode="wait" initial={false}>
            {answer === null ? (
              <RequestPrompt key={`request-${position}`} request={request} onAnswer={choose} />
            ) : (
              <RequestConfirmation
                key={`answer-${position}`}
                answer={request.answers[answer]}
                agentName={request.agentName}
                nextAgentName={other.agentName}
              />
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
            aria-label={`Tab: show the request of ${other.agentName}`}
            onClick={showOther}
            className="relative rounded-sm after:absolute after:-inset-3.5 hover:bg-notch-raised focus-visible:outline-2 focus-visible:outline-notch-ink"
          >
            <Keycap>Tab</Keycap>
          </button>
        </NotchFooter>
      </Notch>
    </div>
  );
}
