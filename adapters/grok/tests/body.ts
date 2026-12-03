import type { SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

const namesOfGrok: Record<string, string> = {
  UserPromptSubmit: "user_prompt_submit",
  PreToolUse: "pre_tool_use",
  PostToolUse: "post_tool_use",
  PostToolUseFailure: "post_tool_use_failure",
  PermissionDenied: "permission_denied",
  Notification: "notification",
  SubagentStart: "subagent_start",
  SubagentStop: "subagent_stop",
  Stop: "stop",
  StopFailure: "stop_failure",
  StopCancelled: "stop_cancelled",
  SessionEnd: "session_end",
};

export function payloadOf(
  sessionIdentifier: string,
  eventName: string,
  fields: Record<string, unknown> = {},
): Record<string, unknown> {
  return {
    cwd: "/Users/someone/blossom",
    hookEventName: namesOfGrok[eventName] ?? eventName,
    hook_event_name: eventName,
    permissionMode: "default",
    permission_mode: "default",
    sessionId: sessionIdentifier,
    session_id: sessionIdentifier,
    timestamp: "2026-12-02T12:00:00+00:00",
    workspaceRoot: "/Users/someone/blossom",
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
