import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  call: string;
  label: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;
const eventsThatStartWork = new Set(["message_submit", "session_busy", "tool_call_before"]);

export function stepsAfter(
  event: HookEvent,
  steps: readonly ToolStep[],
  isANewTurn: boolean,
  endsTheTurn: boolean,
): readonly ToolStep[] {
  if (endsTheTurn) {
    return withRunningStepsFailed(steps);
  }
  const stepsOfTheTurn = isANewTurn && eventsThatStartWork.has(event.name) ? [] : steps;
  const call = event.toolCallIdentifier ?? event.toolName;
  switch (event.name) {
    case "tool_call_before":
      return call === undefined
        ? stepsOfTheTurn
        : withinTheLimit([
            ...stepsOfTheTurn,
            { call, label: event.toolLabel ?? call, status: "in_progress" as const },
          ]);
    case "tool_call_after":
      return withCallEnded(stepsOfTheTurn, call, event.hasToolFailed ? "failed" : "completed");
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
