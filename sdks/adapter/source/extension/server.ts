import { listenForHooks } from "../hook/listener.ts";
import type { ExtensionEvent } from "./event.ts";
import { readExtensionEvent } from "./payload.ts";
import type { ReviewAnswer } from "./review.ts";

interface ExtensionListener {
  observe(event: ExtensionEvent): void;
  review(event: ExtensionEvent, abandoned: AbortSignal): Promise<ReviewAnswer | undefined>;
}

const eventThatAwaitsAnAnswer = "plan_review_requested";

export function listenForExtensionEvents(
  adapterName: string,
  listener: ExtensionListener,
  socketPath: string,
  millisecondsAReviewIsHeld: number,
): Promise<() => void> {
  return listenForHooks(
    {
      adapterName,
      read: (body, processIdentifier) => readExtensionEvent(body, processIdentifier),
      awaitsADecision: (event) => event.name === eventThatAwaitsAnAnswer,
      observe: (event) => listener.observe(event),
      decide: (event, abandoned) => listener.review(event, abandoned),
    },
    socketPath,
    millisecondsAReviewIsHeld,
  );
}
