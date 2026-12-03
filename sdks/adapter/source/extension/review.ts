import type { PermissionOption, PermissionOutcome, ToolCall } from "../protocol/permission.ts";

export type ReviewAnswer = { choice: "execute" } | { choice: "refine"; feedback: string };

const title = "Leave plan mode and start on this plan";
const keepPlanning = "Keep planning: the plan was not approved in Blossom.";
const approve: PermissionOption = { optionId: "approve", name: "Approve", kind: "allow_once" };
const keep: PermissionOption = {
  optionId: "keep",
  name: "Keep planning",
  kind: "reject_once",
  takesNote: true,
};

export const reviewOptions = [approve, keep];

export function toolCallOfReview(plan: string): ToolCall {
  return {
    toolCallId: crypto.randomUUID(),
    title,
    kind: "switch_mode",
    content: [{ type: "content", content: { type: "text", text: plan } }],
  };
}

export function answerOfReview(outcome: PermissionOutcome): ReviewAnswer | undefined {
  if (outcome.outcome !== "selected") {
    return undefined;
  }
  switch (outcome.optionId) {
    case approve.optionId:
      return { choice: "execute" };
    case keep.optionId:
      return { choice: "refine", feedback: outcome.note?.trim() || keepPlanning };
    default:
      return undefined;
  }
}
