import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function uncapturedPayload(
  sessionIdentifier: string,
  eventName: string,
  fields: object = {},
): object {
  return {
    session_id: sessionIdentifier,
    transcript_path: `/home/.gemini/tmp/project/chats/${sessionIdentifier}.json`,
    cwd: "/project",
    hook_event_name: eventName,
    timestamp: "2026-12-01T12:00:00.000Z",
    ...fields,
  };
}

export const confirmation = {
  notification_type: "ToolPermission",
  message: "Tool Confirm Shell Command requires execution",
  details: {
    type: "exec",
    title: "Confirm Shell Command",
    command: "touch probe.txt",
    rootCommand: "touch",
  },
};

export function eventOf(payload: object, processIdentifier?: number): HookEvent {
  const event = readHookEvent(payload, processIdentifier);
  if (event === undefined) {
    throw new Error("the payload is not a hook event");
  }
  return event;
}
