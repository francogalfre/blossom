import { isRecord } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const longestSessionIdentifier = 128;
const longestToolName = 128;
const longestNotificationType = 64;
const longestFolder = 4096;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
): HookEvent | undefined {
  if (!isHookBody(body)) {
    return undefined;
  }
  const { event, payload } = body;
  const sessionIdentifier = textWithin(payload.sessionId, longestSessionIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  return {
    sessionIdentifier,
    name: event,
    toolName: textWithin(payload.toolName, longestToolName),
    folder: textWithin(payload.cwd, longestFolder),
    notificationType: textWithin(
      payload.notification_type ?? payload.notificationType,
      longestNotificationType,
    ),
    isInsideASubagent: textWithin(payload.agentId, longestSessionIdentifier) !== undefined,
    isRecoverable: typeof payload.recoverable === "boolean" ? payload.recoverable : undefined,
    processIdentifier,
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
