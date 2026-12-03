import type { PlanEntry, PlanEntryStatus } from "../protocol/session.ts";
import type { ExtensionEvent } from "./event.ts";

export interface ExtensionStep {
  call: string;
  label: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;

export function stepsAfter(
  event: ExtensionEvent,
  label: string | undefined,
  steps: readonly ExtensionStep[],
  startsATurn: boolean,
  endsTheTurn: boolean,
): readonly ExtensionStep[] {
  if (endsTheTurn) {
    return withRunningStepsFailed(steps);
  }
  const stepsOfTheTurn = startsATurn ? [] : steps;
  const call = event.callIdentifier ?? event.toolName;
  switch (event.name) {
    case "tool_execution_start":
      return call === undefined || label === undefined
        ? stepsOfTheTurn
        : withinTheLimit([...stepsOfTheTurn, { call, label, status: "in_progress" as const }]);
    case "tool_execution_end":
      return withCallEnded(stepsOfTheTurn, call, event.failed ? "failed" : "completed");
    default:
      return stepsOfTheTurn;
  }
}

export function planOf(steps: readonly ExtensionStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: step.label, status: step.status }));
}

export function toolInUseOf(steps: readonly ExtensionStep[]): string {
  return steps.findLast((step) => step.status === "in_progress")?.label ?? "";
}

function withRunningStepsFailed(steps: readonly ExtensionStep[]): readonly ExtensionStep[] {
  return steps.some((step) => step.status === "in_progress")
    ? steps.map((step) =>
        step.status === "in_progress" ? { ...step, status: "failed" as const } : step,
      )
    : steps;
}

function withinTheLimit(steps: readonly ExtensionStep[]): readonly ExtensionStep[] {
  const kept = [...steps];
  while (kept.length > keptStepCount) {
    const finished = kept.findIndex((step) => step.status !== "in_progress");
    kept.splice(finished === -1 ? 0 : finished, 1);
  }
  return kept;
}

function withCallEnded(
  steps: readonly ExtensionStep[],
  call: string | undefined,
  status: PlanEntryStatus,
): readonly ExtensionStep[] {
  const position = steps.findIndex((step) => step.status === "in_progress" && step.call === call);
  if (position === -1) {
    return steps;
  }
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}
