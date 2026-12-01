import { isRecord, type PermissionOption } from "@blossom/adapter";
import { allow, deny, type HookDecision } from "../hook/decision.ts";

const allowOnce: PermissionOption = { optionId: "allow", name: "Allow", kind: "allow_once" };
const rejectOnce: PermissionOption = { optionId: "reject", name: "Reject", kind: "reject_once" };

export const options = [allowOnce, rejectOnce];

export function decisionAfter(outcome: unknown): HookDecision | undefined {
  switch (selectedOption(outcome)) {
    case allowOnce.optionId:
      return allow();
    case rejectOnce.optionId:
      return deny("Rejected in Blossom.");
    default:
      return undefined;
  }
}

function selectedOption(outcome: unknown): unknown {
  return isRecord(outcome) && outcome.outcome === "selected" ? outcome.optionId : undefined;
}
