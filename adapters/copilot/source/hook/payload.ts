import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const longestSessionIdentifier = 128;
const longestToolName = 128;
const longestNotificationType = 64;
const longestFolder = 4096;
const longestToolArguments = 64 * 1024;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isHookBody(body)) {
    return undefined;
  }
  const { event, payload } = body;
  const sessionIdentifier = textWithin(payload.sessionId, longestSessionIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  const toolName = textWithin(payload.toolName, longestToolName);
  return {
    sessionIdentifier,
    name: event,
    toolName,
    toolLabel:
      toolName === undefined ? undefined : labelOfToolCall(toolName, argumentsOf(payload.toolArgs)),
    folder: textWithin(payload.cwd, longestFolder),
    promptTitle: typeof payload.prompt === "string" ? titleOfPrompt(payload.prompt) : undefined,
    notificationType: textWithin(
      payload.notification_type ?? payload.notificationType,
      longestNotificationType,
    ),
    isInsideASubagent: textWithin(payload.agentId, longestSessionIdentifier) !== undefined,
    isRecoverable: typeof payload.recoverable === "boolean" ? payload.recoverable : undefined,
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
