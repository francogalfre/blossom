import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  toolName: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;
const toolThatRunsASubagent = "Task";

export function stepsAfter(
  event: HookEvent,
  steps: readonly ToolStep[],
  isANewTurn: boolean,
): readonly ToolStep[] {
  switch (event.name) {
    case "beforeSubmitPrompt":
      return isANewTurn ? [] : steps;
    case "preToolUse":
      return event.toolName === undefined
        ? steps
        : [...steps, { toolName: event.toolName, status: "in_progress" as const }].slice(
            -keptStepCount,
          );
    case "postToolUse":
      return withCallEnded(steps, event.toolName, "completed");
    case "postToolUseFailure":
      return withCallEnded(steps, event.toolName, "failed");
    case "stop":
      return steps.some((step) => step.status === "in_progress")
        ? steps.map((step) =>
            step.status === "in_progress" ? { ...step, status: "failed" as const } : step,
          )
        : steps;
    default:
      return steps;
  }
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: step.toolName, status: step.status }));
}

export function toolInUseOf(steps: readonly ToolStep[]): string {
  return steps.findLast((step) => step.status === "in_progress")?.toolName ?? "";
}

export function runningSubagentsOf(steps: readonly ToolStep[]): number {
  return steps.filter(
    (step) => step.status === "in_progress" && step.toolName === toolThatRunsASubagent,
  ).length;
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
