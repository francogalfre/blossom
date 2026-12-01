import type { HookEvent } from "../hook/event.ts";

const eventsThatEndATool = new Set(["PostToolUse", "PostToolUseFailure"]);
const noActivity = "";

export function toolInUseAfter(event: HookEvent): string | undefined {
  if (event.subagentIdentifier !== undefined || event.toolName === undefined) {
    return undefined;
  }
  if (event.name === "PreToolUse") {
    return event.toolName;
  }
  return eventsThatEndATool.has(event.name) ? noActivity : undefined;
}
