import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, string> = {},
): object {
  return { session_id: sessionIdentifier, hook_event_name: eventName, ...fields };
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
