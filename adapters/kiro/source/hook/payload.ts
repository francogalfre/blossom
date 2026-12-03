import { isRecord, type SessionTerminal, titleOfPrompt } from "@blossom/adapter";
import { labelOfToolCall } from "../session/label.ts";
import type { HookEvent } from "./event.ts";

const longestSessionIdentifier = 128;
const longestEventName = 64;
const longestToolName = 128;
const longestFolder = 4096;

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isRecord(body)) {
    return undefined;
  }
  const sessionIdentifier = textWithin(body.session_id, longestSessionIdentifier);
  const eventName = textWithin(body.hook_event_name, longestEventName);
  if (sessionIdentifier === undefined || eventName === undefined) {
    return undefined;
  }
  const toolName = textWithin(body.tool_name, longestToolName);
  return {
    sessionIdentifier,
    name: `${eventName.charAt(0).toUpperCase()}${eventName.slice(1)}`,
    toolName,
    toolInput: body.tool_input,
    toolLabel: toolName === undefined ? undefined : labelOfToolCall(toolName, body.tool_input),
    hasToolFailed: isRecord(body.tool_response) && body.tool_response.success === false,
    folder: textWithin(body.cwd, longestFolder),
    promptTitle: typeof body.prompt === "string" ? titleOfPrompt(body.prompt) : undefined,
    processIdentifier,
    terminal,
  };
}

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
