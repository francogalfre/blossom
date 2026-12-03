import { listenForHooks } from "../hook/listener.ts";
import type { HookDecision } from "./decision.ts";
import { claudeCodeDialect, type HookDialect } from "./dialect.ts";
import type { HookEvent } from "./event.ts";
import { readHookEvent } from "./payload.ts";

interface HookListener {
  observe(event: HookEvent): void;
  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined>;
}

export function listenForHookEvents(
  adapterName: string,
  listener: HookListener,
  socketPath: string,
  millisecondsAHookIsHeld: number,
  dialect: HookDialect = claudeCodeDialect,
): Promise<() => void> {
  return listenForHooks(
    {
      adapterName,
      read: (body, processIdentifier, terminal, folder) =>
        readHookEvent(body, processIdentifier, terminal, folder, dialect),
      awaitsADecision: (event) => event.name === "PermissionRequest",
      observe: (event) => listener.observe(event),
      decide: (event, abandoned) =>
        listener
          .decide(event, abandoned)
          .then((decision) => (decision === undefined ? undefined : dialect.answerOf(decision))),
    },
    socketPath,
    millisecondsAHookIsHeld,
  );
}
