import { isRecord, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

const eventOfAPrompt = "pre_llm_call";
const statusOfAFailedTool = "error";
const longestIdentifier = 128;
const longestToolName = 128;
const longestWord = 64;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
): HookEvent | undefined {
  if (!isRecord(body)) {
    return undefined;
  }
  const name = textWithin(body.hook_event_name, longestWord);
  const sessionIdentifier = textWithin(body.session_id, longestIdentifier);
  if (name === undefined || sessionIdentifier === undefined) {
    return undefined;
  }
  const extra = isRecord(body.extra) ? body.extra : {};
  const toolName = textWithin(body.tool_name, longestToolName);
  const prompt = name === eventOfAPrompt ? textOfPrompt(extra.user_message) : undefined;
  return {
    sessionIdentifier,
    name,
    toolCallIdentifier: textWithin(extra.tool_call_id, longestIdentifier),
    toolName,
    toolLabel: toolName === undefined ? undefined : labelOfToolCall(toolName, body.tool_input),
    hasToolFailed: extra.status === statusOfAFailedTool,
    promptTitle: prompt === undefined ? undefined : titleOfPrompt(prompt),
    inputKind: textWithin(extra.kind, longestWord),
    hasTurnFailed: extra.failed === true,
    childSession: textWithin(extra.child_session_id, longestIdentifier),
    processIdentifier,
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

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
