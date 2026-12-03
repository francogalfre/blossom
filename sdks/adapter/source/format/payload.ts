import type { SessionTerminal } from "../protocol/session.ts";
import { titleOfPrompt } from "../session/prompt.ts";
import { isRecord } from "../value/record.ts";
import type { HookEvent } from "./event.ts";
import { readSuggestedRule } from "./rule.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  transcript_path: string;
  tool_name?: unknown;
  tool_use_id?: unknown;
  tool_input?: unknown;
  permission_suggestions?: unknown;
  notification_type?: unknown;
  agent_id?: unknown;
  agent_type?: unknown;
  background_tasks?: unknown;
  cwd?: unknown;
  prompt?: unknown;
}

interface BackgroundTask {
  type?: unknown;
  status?: unknown;
}

export function readHookEvent(
  body: unknown,
  processIdentifier?: number,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isHookPayload(body)) {
    return undefined;
  }
  return {
    sessionIdentifier: body.session_id,
    name: body.hook_event_name,
    toolName: textOrNothing(body.tool_name),
    toolUseIdentifier: textOrNothing(body.tool_use_id),
    toolInput: body.tool_input,
    suggestedRule: readSuggestedRule(body.permission_suggestions),
    notificationType: textOrNothing(body.notification_type),
    subagentIdentifier: textOrNothing(body.agent_id),
    agentType: textOrNothing(body.agent_type),
    hasRunningSubagent: hasRunningSubagent(body.background_tasks),
    workingDirectory: textOrNothing(body.cwd),
    promptTitle: typeof body.prompt === "string" ? titleOfPrompt(body.prompt) : undefined,
    transcriptPath: body.transcript_path,
    processIdentifier,
    terminal,
  };
}

function isHookPayload(body: unknown): body is HookPayload {
  return (
    isRecord(body) &&
    typeof body.session_id === "string" &&
    typeof body.hook_event_name === "string" &&
    typeof body.transcript_path === "string"
  );
}

function hasRunningSubagent(backgroundTasks: unknown): boolean {
  return Array.isArray(backgroundTasks) && backgroundTasks.some(isRunningSubagent);
}

function isRunningSubagent(backgroundTask: unknown): boolean {
  if (!isRecord(backgroundTask)) {
    return false;
  }
  const { type, status }: BackgroundTask = backgroundTask;
  return type === "subagent" && status === "running";
}

function textOrNothing(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}
