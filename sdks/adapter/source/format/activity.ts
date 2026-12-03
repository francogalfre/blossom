import type { HookEvent } from "./event.ts";
import { labelOfToolCall } from "./label.ts";
import type { AgentTools } from "./tools.ts";

const eventsAfterWhichNoToolRuns = new Set([
  "PostToolUse",
  "PostToolUseFailure",
  "PostToolBatch",
  "UserPromptSubmit",
]);
const noActivity = "";

export function toolInUseAfter(tools: AgentTools, event: HookEvent): string | undefined {
  if (event.subagentIdentifier !== undefined) {
    return undefined;
  }
  if (event.name === "PreToolUse") {
    return event.toolName === undefined
      ? noActivity
      : labelOfToolCall(tools, event.toolName, event.toolInput);
  }
  return eventsAfterWhichNoToolRuns.has(event.name) ? noActivity : undefined;
}
