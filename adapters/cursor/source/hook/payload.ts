import { isRecord } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  tool_name?: unknown;
  status?: unknown;
  folder?: unknown;
}

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
): HookEvent | undefined {
  if (!isHookPayload(body)) {
    return undefined;
  }
  return {
    sessionIdentifier: body.session_id,
    name: body.hook_event_name,
    toolName: textOrNothing(body.tool_name),
    status: textOrNothing(body.status),
    folder: textOrNothing(body.folder),
    processIdentifier,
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
  return typeof value === "string" && value !== "" ? value : undefined;
}
