import { isRecord } from "@blossom/adapter";
import type { HookEvent } from "./event.ts";

interface HookPayload {
  session_id: string;
  hook_event_name: string;
  notification_type?: unknown;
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
    notificationType:
      typeof body.notification_type === "string" ? body.notification_type : undefined,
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
