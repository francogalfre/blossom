import { listenForHooks } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";
import { readHookEvent } from "./payload.ts";

const noHookIsHeld = 0;

interface HookObserver {
  observe(event: HookEvent): void;
}

export function listenForCopilotHooks(
  observer: HookObserver,
  socketPath: string,
): Promise<() => void> {
  return listenForHooks(
    {
      adapterName: "copilot",
      read: readHookEvent,
      awaitsADecision: () => false,
      observe: (event) => observer.observe(event),
      decide: () => Promise.resolve(undefined),
    },
    socketPath,
    noHookIsHeld,
  );
}
