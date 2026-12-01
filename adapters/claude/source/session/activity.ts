import type { HookEvent } from "../hook/event.ts";

const eventsAfterWhichNoToolRuns = new Set([
  "PostToolUse",
  "PostToolUseFailure",
  "PostToolBatch",
  "UserPromptSubmit",
]);
const noActivity = "";

export function toolInUseAfter(event: HookEvent): string | undefined {
  if (event.subagentIdentifier !== undefined) {
    return undefined;
  }
  if (event.name === "PreToolUse") {
    return event.toolName ?? noActivity;
  }
  return eventsAfterWhichNoToolRuns.has(event.name) ? noActivity : undefined;
}
