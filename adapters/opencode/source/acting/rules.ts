import { type Approval, isRecord } from "@blossom/adapter";

export interface PermissionRule {
  action: string;
  resource: string;
  effect: "allow" | "ask" | "deny";
}

const actionsAskedBefore: Record<Approval, string[]> = {
  ask_before_commands: ["shell"],
  ask_before_edits: ["shell", "edit"],
};
const effects = new Set(["allow", "ask", "deny"]);
const mostRulesRead = 1024;

export function rulesOfApproval(
  approval: Approval,
  rulesOfTheAgent: readonly PermissionRule[],
): PermissionRule[] {
  return actionsAskedBefore[approval].flatMap((action): PermissionRule[] => [
    { action, resource: "*", effect: "ask" },
    ...rulesOfTheAgent
      .filter((rule) => matchesWildcard(action, rule.action))
      .map((rule): PermissionRule => ({
        action,
        resource: rule.resource,
        effect: rule.effect === "allow" ? "ask" : rule.effect,
      })),
  ]);
}

export function permissionRulesOf(value: unknown): PermissionRule[] | undefined {
  if (!Array.isArray(value) || value.length > mostRulesRead) {
    return undefined;
  }
  const rules = value.filter(
    (rule): rule is PermissionRule =>
      isRecord(rule) &&
      typeof rule.action === "string" &&
      typeof rule.resource === "string" &&
      typeof rule.effect === "string" &&
      effects.has(rule.effect),
  );
  return rules.length === value.length ? rules : undefined;
}

function matchesWildcard(text: string, pattern: string): boolean {
  const expression = pattern
    .replace(/[.+^${}()|[\]\\]/g, "\\$&")
    .replaceAll("*", ".*")
    .replaceAll("?", ".");
  return new RegExp(`^${expression}$`, "s").test(text);
}
