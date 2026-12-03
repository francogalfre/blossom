import { isRecord, type SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  cwd?: unknown;
}

export function readHookEvent(
  body: unknown,
  processIdentifier: number | undefined,
  terminal?: SessionTerminal,
): HookEvent | undefined {
  if (!isHookPayload(body)) {
    return undefined;
  }
  return {
    sessionIdentifier: body.session_id,
    name: body.hook_event_name,
    folder: typeof body.cwd === "string" ? body.cwd : undefined,
    processIdentifier,
    terminal,
  };
}

function isHookPayload(body: unknown): body is HookPayload {
  return (
    isRecord(body) &&
    typeof body.session_id === "string" &&
    typeof body.hook_event_name === "string"
  );
}
