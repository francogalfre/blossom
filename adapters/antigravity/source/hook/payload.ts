import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const longestSessionIdentifier = 128;
const longestToolName = 128;
const longestToolCallIdentifier = 256;
const longestFolder = 4096;
const longestToolArguments = 64 * 1024;
const reasonOfAnError = "ERROR";

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isHookBody(body)) {
    return undefined;
  }
  const { event, payload } = body;
  const sessionIdentifier = textWithin(payload.conversationId, longestSessionIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  const toolCall = isRecord(payload.toolCall) ? payload.toolCall : {};
  const toolName = textWithin(toolCall.name, longestToolName);
  return {
    sessionIdentifier,
    name: event,
    toolName,
    toolCallIdentifier: textWithin(toolCall.id, longestToolCallIdentifier),
    toolLabel:
      toolName === undefined ? undefined : labelOfToolCall(toolName, argumentsOf(toolCall.args)),
    folder: textWithin(payload.cwd, longestFolder) ?? firstWorkspaceOf(payload.workspacePaths),
    promptTitle:
      typeof payload.lastUserInput === "string" ? titleOfPrompt(payload.lastUserInput) : undefined,
    hasFailed:
      (typeof payload.error === "string" && payload.error !== "") ||
      payload.terminationReason === reasonOfAnError,
    processIdentifier,
    terminal,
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

function firstWorkspaceOf(workspacePaths: unknown): string | undefined {
  return Array.isArray(workspacePaths) ? textWithin(workspacePaths[0], longestFolder) : undefined;
}

function argumentsOf(toolArguments: unknown): Record<string, unknown> | undefined {
  if (isRecord(toolArguments)) {
    return toolArguments;
  }
  if (typeof toolArguments !== "string" || toolArguments.length > longestToolArguments) {
    return undefined;
  }
  try {
    const parsed: unknown = JSON.parse(toolArguments);
    return isRecord(parsed) ? parsed : undefined;
  } catch {
    return undefined;
  }
}

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
