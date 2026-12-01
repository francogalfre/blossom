import type { SuggestedRule } from "./rule.ts";

export interface HookDecision {
  hookSpecificOutput: {
    hookEventName: "PermissionRequest";
    decision: Allowance | Denial;
  };
}

interface Allowance {
  behavior: "allow";
  updatedPermissions?: [RuleForTheSession];
  updatedInput?: Record<string, unknown>;
}

interface RuleForTheSession extends SuggestedRule {
  type: "addRules";
  behavior: "allow";
  destination: "session";
}

interface Denial {
  behavior: "deny";
  message: string;
}

export function allow(): HookDecision {
  return decide({ behavior: "allow" });
}

export function allowForTheSession(suggestedRule: SuggestedRule): HookDecision {
  return decide({
    behavior: "allow",
    updatedPermissions: [
      { type: "addRules", rules: suggestedRule.rules, behavior: "allow", destination: "session" },
    ],
  });
}

export function allowWithInput(updatedInput: Record<string, unknown>): HookDecision {
  return decide({ behavior: "allow", updatedInput });
}

export function deny(message: string): HookDecision {
  return decide({ behavior: "deny", message });
}

function decide(decision: Allowance | Denial): HookDecision {
  return { hookSpecificOutput: { hookEventName: "PermissionRequest", decision } };
}
