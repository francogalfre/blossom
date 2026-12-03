import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, string> = {},
): Record<string, string> {
  return {
    event: eventName,
    session: sessionIdentifier,
    workspace: "/Users/someone/blossom",
    ...fields,
  };
}

export function inputOf(input: Record<string, unknown>): Record<string, string> {
  return { input: JSON.stringify(input) };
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
