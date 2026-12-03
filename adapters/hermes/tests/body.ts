import type { HookEvent } from "../source/hook/event.ts";
import { readHookEvent } from "../source/hook/payload.ts";

export function hookBody(
  sessionIdentifier: string,
  eventName: string,
  extra: Record<string, unknown> = {},
  tool: { name: string; input: Record<string, unknown> } | undefined = undefined,
): Record<string, unknown> {
  return {
    hook_event_name: eventName,
    tool_name: tool?.name ?? null,
    tool_input: tool?.input ?? null,
    session_id: sessionIdentifier,
    cwd: "/Users/someone",
    profile: "default",
    extra: { kanban_task_id: "", ...extra },
  };
}

export function eventOf(body: object, processIdentifier?: number): HookEvent {
  const event = readHookEvent(body, processIdentifier);
  if (event === undefined) {
    throw new Error("the body is not a hook event");
  }
  return event;
}
