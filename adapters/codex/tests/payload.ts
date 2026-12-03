import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

const eventsOfATurn = new Set([
  "UserPromptSubmit",
  "PreToolUse",
  "PermissionRequest",
  "PostToolUse",
  "SubagentStart",
  "SubagentStop",
  "Stop",
  "Interrupt",
]);

export function hook(sessionIdentifier: string, eventName: string, fields: object = {}): object {
  return {
    session_id: sessionIdentifier,
    transcript_path: null,
    cwd: "/project",
    hook_event_name: eventName,
    model: "gpt-5.5-codex",
    ...(eventsOfATurn.has(eventName) ? { turn_id: "turn-1", permission_mode: "default" } : {}),
    ...fields,
  };
}

export function modelRequest(
  sessionIdentifier: string,
  eventName: "PreModelRequest" | "PostModelRequest",
  fields: object = {},
): object {
  const outcome =
    eventName === "PostModelRequest"
      ? { status: "completed", error: null, token_usage: null, response_id: "response-1" }
      : {};
  return {
    kind: "sampling",
    request_id: "request-1",
    attempt_number: 1,
    session_id: sessionIdentifier,
    thread_id: sessionIdentifier,
    turn_id: "turn-1",
    cwd: "/project",
    transcript_path: null,
    model: "gpt-5.5-codex",
    hook_event_name: eventName,
    ...outcome,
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
