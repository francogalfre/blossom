import {
  isRecord,
  type PermissionOption,
  type PermissionOutcome,
  type ToolCall,
} from "@blossom/adapter";
import { allowWithInput, deny, type HookDecision } from "../hook/decision.ts";

export interface AskedPlan {
  input: Record<string, unknown>;
  plan: string;
}

const title = "Leave plan mode and start on this plan";
const keepPlanning = "Keep planning: the plan was not approved in Blossom.";
const approve: PermissionOption = { optionId: "approve", name: "Approve", kind: "allow_once" };
const keep: PermissionOption = {
  optionId: "keep",
  name: "Keep planning",
  kind: "reject_once",
  takesNote: true,
};

export const planOptions = [approve, keep];

export function askedPlanOf(toolInput: unknown): AskedPlan | undefined {
  return isRecord(toolInput) && typeof toolInput.plan === "string"
    ? { input: toolInput, plan: toolInput.plan }
    : undefined;
}

export function toolCallOfPlan(asked: AskedPlan): ToolCall {
  return {
    toolCallId: crypto.randomUUID(),
    title,
    kind: "switch_mode",
    content: [{ type: "content", content: { type: "text", text: asked.plan } }],
  };
}

export function decisionAfterPlan(
  outcome: PermissionOutcome,
  asked: AskedPlan,
): HookDecision | undefined {
  if (outcome.outcome !== "selected") {
    return undefined;
  }
  switch (outcome.optionId) {
    case approve.optionId:
      return allowWithInput(asked.input);
    case keep.optionId:
      return deny(outcome.note ?? keepPlanning);
    default:
      return undefined;
  }
}
