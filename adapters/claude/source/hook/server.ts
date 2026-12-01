import { listenForHooks } from "@blossom/adapter";
import type { HookDecision } from "./decision.ts";
import type { HookEvent } from "./event.ts";
import { readHookEvent } from "./payload.ts";

interface HookListener {
  observe(event: HookEvent): void;
  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined>;
}

export function listenForClaudeCodeHooks(
  listener: HookListener,
  socketPath: string,
  millisecondsAHookIsHeld: number,
): Promise<() => void> {
  return listenForHooks(
    {
      adapterName: "claude",
      read: readHookEvent,
      awaitsADecision: (event) => event.name === "PermissionRequest",
      observe: (event) => listener.observe(event),
      decide: (event, abandoned) => listener.decide(event, abandoned),
    },
    socketPath,
    millisecondsAHookIsHeld,
  );
}
