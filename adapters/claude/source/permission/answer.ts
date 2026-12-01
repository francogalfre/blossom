import type { PermissionOption } from "@blossom/adapter";
import { allow, allowForTheSession, deny, type HookDecision } from "../hook/decision.ts";
import { isRecord } from "../hook/record.ts";
import type { SuggestedRule } from "../hook/rule.ts";

const allowOnce: PermissionOption = { optionId: "allow", name: "Allow", kind: "allow_once" };
const allowAlways: PermissionOption = { optionId: "always", name: "Always", kind: "allow_always" };
const rejectOnce: PermissionOption = { optionId: "reject", name: "Reject", kind: "reject_once" };

export function optionsFor(suggestedRule: SuggestedRule | undefined): PermissionOption[] {
  return suggestedRule === undefined
    ? [allowOnce, rejectOnce]
    : [allowOnce, allowAlways, rejectOnce];
}

export function decisionAfter(
  outcome: unknown,
  suggestedRule: SuggestedRule | undefined,
): HookDecision | undefined {
  switch (selectedOption(outcome)) {
    case allowOnce.optionId:
      return allow();
    case allowAlways.optionId:
      return suggestedRule === undefined ? undefined : allowForTheSession(suggestedRule);
    case rejectOnce.optionId:
      return deny("Rejected in Blossom.");
    default:
      return undefined;
  }
}

function selectedOption(outcome: unknown): unknown {
  return isRecord(outcome) && outcome.outcome === "selected" ? outcome.optionId : undefined;
}
