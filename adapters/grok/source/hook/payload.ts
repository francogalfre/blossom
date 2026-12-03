import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const eventOfTheParentAboutAChild = "SubagentStart";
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
  const sessionIdentifier = textWithin(payload.sessionId, longestIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  const toolName = textWithin(payload.toolName, longestToolName);
  return {
    sessionIdentifier,
    name: event,
    promptIdentifier: textWithin(payload.promptId, longestIdentifier),
    toolUseIdentifier: textWithin(payload.toolUseId, longestIdentifier),
    toolName,
    toolLabel: toolName === undefined ? undefined : labelOfToolCall(toolName, payload.toolInput),
    folder: textWithin(payload.cwd, longestFolder),
    promptTitle: typeof payload.prompt === "string" ? titleOfPrompt(payload.prompt) : undefined,
    notificationType: textWithin(payload.notificationType, longestWord),
    subagentIdentifier: textWithin(payload.subagentId, longestIdentifier),
    isInsideASubagent:
      event !== eventOfTheParentAboutAChild &&
      textWithin(payload.subagentType, longestToolName) !== undefined,
    reason: textWithin(payload.reason, longestWord),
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

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
