import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  tool_name?: unknown;
  notification_type?: unknown;
  agent_id?: unknown;
  agent_type?: unknown;
  background_tasks?: unknown;
}

interface BackgroundTask {
  type?: unknown;
  status?: unknown;
}

export function readHookEvent(body: unknown): HookEvent | undefined {
  if (!isHookPayload(body)) {
    return undefined;
  }
  return {
    sessionIdentifier: body.session_id,
    name: body.hook_event_name,
    toolName: textOrNothing(body.tool_name),
    notificationType: textOrNothing(body.notification_type),
    subagentIdentifier: textOrNothing(body.agent_id),
    agentType: textOrNothing(body.agent_type),
    hasRunningSubagent: hasRunningSubagent(body.background_tasks),
  };
}

function isHookPayload(body: unknown): body is HookPayload {
  return (
    isObject(body) &&
    typeof body.session_id === "string" &&
    typeof body.hook_event_name === "string"
  );
}

function hasRunningSubagent(backgroundTasks: unknown): boolean {
  return Array.isArray(backgroundTasks) && backgroundTasks.some(isRunningSubagent);
}

function isRunningSubagent(backgroundTask: unknown): boolean {
  if (!isObject(backgroundTask)) {
    return false;
  }
  const { type, status }: BackgroundTask = backgroundTask;
  return type === "subagent" && status === "running";
}

function textOrNothing(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}
