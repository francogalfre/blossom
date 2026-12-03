import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  tool_name?: unknown;
  tool_input?: unknown;
  agent_id?: unknown;
  agent_type?: unknown;
  kind?: unknown;
  status?: unknown;
  cwd?: unknown;
  prompt?: unknown;
  transcript_path?: unknown;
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
    toolInput: body.tool_input,
    subagentIdentifier: textOrNothing(body.agent_id),
    agentType: textOrNothing(body.agent_type),
    modelRequestKind: textOrNothing(body.kind),
    modelRequestStatus: textOrNothing(body.status),
    folder: textOrNothing(body.cwd),
    promptTitle: typeof body.prompt === "string" ? titleOfPrompt(body.prompt) : undefined,
    processIdentifier,
    transcriptPath: textOrNothing(body.transcript_path),
    terminal,
  };
}

function isHookPayload(body: unknown): body is HookPayload {
  return (
    isRecord(body) &&
    typeof body.session_id === "string" &&
    typeof body.hook_event_name === "string"
  );
}

function textOrNothing(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}
