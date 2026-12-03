import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const eventOfAPrompt = "pre_agent";
const statusOfAFailedTool = "failure";
const longestIdentifier = 128;
const longestToolName = 128;
const longestWord = 64;
const longestFolder = 4096;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isHookBody(body)) {
    return undefined;
  }
  const { event, payload } = body;
  const sessionIdentifier = textWithin(payload.session_id, longestIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  const toolName = textWithin(payload.tool_name, longestToolName);
  const isAPrompt = event === eventOfAPrompt;
  return {
    sessionIdentifier,
    parentIdentifier: textWithin(payload.parent_session_id, longestIdentifier),
    name: event,
    toolCallIdentifier: textWithin(payload.tool_call_id, longestIdentifier),
    toolName,
    toolLabel: toolName === undefined ? undefined : labelOfToolCall(toolName, payload.tool_input),
    hasToolFailed: payload.tool_status === statusOfAFailedTool,
    folder: textWithin(payload.cwd, longestFolder),
    promptTitle:
      isAPrompt && typeof payload.prompt === "string" ? titleOfPrompt(payload.prompt) : undefined,
    notificationType: textWithin(payload.notification_type, longestWord),
    processIdentifier,
    terminal: isAPrompt ? terminal : undefined,
  };
}

function isHookBody(body: unknown): body is HookBody {
  return (
    isRecord(body) &&
    typeof body.event === "string" &&
    isRecord(body.payload) &&
    !Array.isArray(body.payload)
  );
}

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
