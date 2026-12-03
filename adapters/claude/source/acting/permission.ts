import type { HookDecision } from "@blossom/adapter";
import type { HookFields } from "./stream.ts";

const unanswered = "Not answered in Blossom.";

export function permissionFieldsOf(request: Record<string, unknown>): HookFields {
  return {
    hook_event_name: "PermissionRequest",
    tool_name: request.tool_name,
    tool_input: request.input,
    permission_suggestions: request.permission_suggestions,
    agent_id: request.agent_id,
  };
}

export function permissionResultOf(decision: HookDecision | undefined, input: unknown): object {
  const result = decision?.hookSpecificOutput.decision;
  if (result === undefined) {
    return { behavior: "deny", message: unanswered };
  }
  if (result.behavior === "deny") {
    return { behavior: "deny", message: result.message };
  }
  return {
    behavior: "allow",
    updatedInput: result.updatedInput ?? input,
    ...(result.updatedPermissions === undefined
      ? {}
      : { updatedPermissions: result.updatedPermissions }),
  };
}
