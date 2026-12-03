import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

const eventOfAPrompt = "message_submit";
const eventOfIdleness = "session_idle";
const answerOfAFailedTool = "false";
const longestIdentifier = 128;
const longestToolName = 128;
const longestWord = 64;
const longestFolder = 4096;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isRecord(body)) {
    return undefined;
  }
  const name = textWithin(body.event, longestWord);
  const sessionIdentifier = textWithin(body.session, longestIdentifier);
  if (name === undefined || sessionIdentifier === undefined) {
    return undefined;
  }
  const toolName = textWithin(body.tool, longestToolName);
  const input = recordIn(body.input);
  const isAPrompt = name === eventOfAPrompt;
  const message = isAPrompt && typeof body.message === "string" ? body.message : undefined;
  return {
    sessionIdentifier,
    name,
    toolCallIdentifier: textWithin(body.call, longestIdentifier),
    toolName,
    toolLabel:
      toolName === undefined ? undefined : labelOfToolCall(toolName, recordIn(body.arguments)),
    hasToolFailed: body.success === answerOfAFailedTool,
    folder: textWithin(body.workspace, longestFolder),
    promptTitle: message === undefined ? undefined : titleOfPrompt(message),
    waitReason: textWithin(input?.reason, longestWord),
    turnStatus: textWithin(
      name === eventOfIdleness ? input?.last_turn_status : input?.status,
      longestWord,
    ),
    subagentIdentifier: textWithin(input?.agent_id, longestIdentifier),
    processIdentifier,
    terminal: isAPrompt ? terminal : undefined,
  };
}

function recordIn(text: unknown): Record<string, unknown> | undefined {
  if (typeof text !== "string") {
    return undefined;
  }
  try {
    const value: unknown = JSON.parse(text);
    return isRecord(value) && !Array.isArray(value) ? value : undefined;
  } catch {
    return undefined;
  }
}

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
