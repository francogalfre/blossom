import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  toolName: string;
  label: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;
const toolOfASubagent = "invoke_sub_agent";

export function stepsAfter(
  event: HookEvent,
  steps: readonly ToolStep[],
  isANewTurn: boolean,
): readonly ToolStep[] {
  const stepsOfTheTurn = isANewTurn && startsWork(event) ? [] : steps;
  switch (event.name) {
    case "PreToolUse":
      return event.toolName === undefined
        ? stepsOfTheTurn
        : withinTheLimit([
            ...stepsOfTheTurn,
            {
              toolName: event.toolName,
              label: event.toolLabel ?? event.toolName,
              status: "in_progress" as const,
            },
          ]);
    case "PostToolUse":
      return withCallEnded(
        stepsOfTheTurn,
        event.toolName,
        event.hasToolFailed ? "failed" : "completed",
      );
    case "Stop":
      return withRunningStepsFailed(stepsOfTheTurn);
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

export function subagentsRunningIn(steps: readonly ToolStep[]): number {
  return steps.filter((step) => step.status === "in_progress" && step.toolName === toolOfASubagent)
    .length;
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
  toolName: string | undefined,
  status: PlanEntryStatus,
): readonly ToolStep[] {
  const position = steps.findIndex(
    (step) => step.status === "in_progress" && step.toolName === toolName,
  );
  if (position === -1) {
    return steps;
  }
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}
