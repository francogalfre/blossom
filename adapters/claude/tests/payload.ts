import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hook(sessionIdentifier: string, eventName: string, fields: object = {}): object {
  return {
    session_id: sessionIdentifier,
    transcript_path: `/transcripts/${sessionIdentifier}.jsonl`,
    cwd: "/project",
    hook_event_name: eventName,
    ...fields,
  };
}

export function eventOf(
  payload: object,
  processIdentifier?: number,
  terminal?: SessionTerminal,
): HookEvent {
  const event = readHookEvent(payload, processIdentifier, terminal);
  if (event === undefined) {
    throw new Error("the payload is not a hook event");
  }
  return event;
}
