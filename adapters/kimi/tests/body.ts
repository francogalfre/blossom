import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function payloadOf(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): Record<string, unknown> {
  return {
    hook_event_name: eventName,
    session_id: sessionIdentifier,
    cwd: "/Users/someone/blossom",
    client_type: "kimi_code_cli",
    session_title: "Fix the flaky notch tests",
    ...fields,
  };
}

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): object {
  return { event: eventName, payload: payloadOf(sessionIdentifier, eventName, fields) };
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
