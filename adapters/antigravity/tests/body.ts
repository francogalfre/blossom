import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): object {
  return {
    event: eventName,
    payload: {
      conversationId: sessionIdentifier,
      hookEventName: eventName,
      modelName: "gemini-3.6-flash-medium",
      ...fields,
    },
  };
}

export function eventOf(body: object, processIdentifier?: number): HookEvent {
  const event = readHookEvent(body, processIdentifier);
  if (event === undefined) {
    throw new Error("the body is not a hook event");
  }
  return event;
}
