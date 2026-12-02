import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  call: string;
  label: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;

export function stepsAfter(
  event: HookEvent,
  steps: readonly ToolStep[],
  isANewTurn: boolean,
  endsTheTurn: boolean,
): readonly ToolStep[] {
  if (endsTheTurn) {
    return withRunningStepsFailed(steps);
  }
  const stepsOfTheTurn = isANewTurn && startsWork(event) ? [] : steps;
  const call = event.toolUseIdentifier ?? event.toolName;
  switch (event.name) {
    case "PreToolUse":
      return call === undefined
        ? stepsOfTheTurn
        : withinTheLimit([
            ...stepsOfTheTurn,
            { call, label: event.toolLabel ?? call, status: "in_progress" as const },
          ]);
    case "PostToolUse":
      return withCallEnded(stepsOfTheTurn, call, "completed");
    case "PostToolUseFailure":
    case "PermissionDenied":
      return withCallEnded(stepsOfTheTurn, call, "failed");
    default:
      return stepsOfTheTurn;
  }
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: step.label, status: step.status }));
}

export function toolInUseOf(steps: readonly ToolStep[]): string {
  return steps.findLast((step) => step.status === "in_progress")?.label ?? "";
}

function startsWork(event: HookEvent): boolean {
  return event.name === "UserPromptSubmit" || event.name === "PreToolUse";
}

function withRunningStepsFailed(steps: readonly ToolStep[]): readonly ToolStep[] {
  return steps.some((step) => step.status === "in_progress")
    ? steps.map((step) =>
        step.status === "in_progress" ? { ...step, status: "failed" as const } : step,
      )
    : steps;
}

function withinTheLimit(steps: readonly ToolStep[]): readonly ToolStep[] {
  const kept = [...steps];
  while (kept.length > keptStepCount) {
    const finished = kept.findIndex((step) => step.status !== "in_progress");
    kept.splice(finished === -1 ? 0 : finished, 1);
  }
  return kept;
}

function withCallEnded(
  steps: readonly ToolStep[],
  call: string | undefined,
  status: PlanEntryStatus,
): readonly ToolStep[] {
  const position = steps.findIndex((step) => step.status === "in_progress" && step.call === call);
  if (position === -1) {
    return steps;
  }
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}
