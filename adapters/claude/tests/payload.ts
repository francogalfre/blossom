import { type HookEvent, readHookEvent, type SessionTerminal } from "@blossom/adapter";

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
