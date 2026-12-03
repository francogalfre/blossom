import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

interface HookBody {
  event: string;
  payload: Record<string, unknown>;
}

const eventOfAPrompt = "UserPromptSubmit";
const longestIdentifier = 128;
const longestToolName = 128;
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
  const prompt = event === eventOfAPrompt ? textOfPrompt(payload.prompt) : undefined;
  return {
    sessionIdentifier,
    name: event,
    toolCallIdentifier: textWithin(payload.tool_call_id, longestIdentifier),
    toolName,
    toolLabel: toolName === undefined ? undefined : labelOfToolCall(toolName, payload.tool_input),
    folder: textWithin(payload.cwd, longestFolder),
    promptTitle: prompt === undefined ? undefined : titleOfPrompt(prompt),
    processIdentifier,
    terminal: event === eventOfAPrompt ? terminal : undefined,
  };
}

function textOfPrompt(prompt: unknown): string | undefined {
  if (typeof prompt === "string") {
    return prompt;
  }
  if (!Array.isArray(prompt)) {
    return undefined;
  }
  return prompt
    .filter((part) => isRecord(part) && part.type === "text" && typeof part.text === "string")
    .map((part: { text: string }) => part.text)
    .join("");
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
