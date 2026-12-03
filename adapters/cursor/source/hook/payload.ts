import { isRecord, type SessionTerminal } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  tool_name?: unknown;
  status?: unknown;
  folder?: unknown;
}

const sessionIdentifierTheHooksSend = /^[0-9A-Za-z._-]{1,64}$/;
const toolNameTheHooksSend = /^[0-9A-Za-z_:.-]{1,64}$/;
const statusesTheHooksSend = new Set(["completed", "aborted", "error"]);
const longestFolder = 4096;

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
    toolName: matching(body.tool_name, (text) => toolNameTheHooksSend.test(text)),
    status: matching(body.status, (text) => statusesTheHooksSend.has(text)),
    folder: matching(body.folder, (text) => text.length <= longestFolder),
    processIdentifier,
    terminal,
  };
}

function isHookPayload(body: unknown): body is HookPayload {
  return (
    isRecord(body) &&
    typeof body.session_id === "string" &&
    sessionIdentifierTheHooksSend.test(body.session_id) &&
    typeof body.hook_event_name === "string"
  );
}

function matching(value: unknown, isAccepted: (text: string) => boolean): string | undefined {
  return typeof value === "string" && value !== "" && isAccepted(value) ? value : undefined;
}
