import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): object {
  return {
    event: eventName,
    payload: { sessionId: sessionIdentifier, timestamp: 1_764_633_600_000, ...fields },
  };
}

export function eventOf(
  body: object,
  processIdentifier?: number,
  terminal?: SessionTerminal,
): HookEvent {
  const event = readHookEvent(body, processIdentifier, terminal);
  if (event === undefined) {
    throw new Error("the body is not a hook event");
  }
  return event;
}
