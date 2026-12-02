import { labelOfTool, type PlanEntry, type PlanEntryStatus } from "@blossom/adapter";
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
  const stepsOfTheTurn = isANewTurn && startsWork(event) ? [] : steps;
  switch (event.name) {
    case "preToolUse":
      return event.toolName === undefined
        ? stepsOfTheTurn
        : withinTheLimit([
            ...stepsOfTheTurn,
            { toolName: event.toolName, status: "in_progress" as const },
          ]);
    case "postToolUse":
      return withCallEnded(stepsOfTheTurn, event.toolName, "completed");
    case "postToolUseFailure":
      return withCallEnded(stepsOfTheTurn, event.toolName, "failed");
    case "stop":
      return stepsOfTheTurn.some((step) => step.status === "in_progress")
        ? stepsOfTheTurn.map((step) =>
            step.status === "in_progress" ? { ...step, status: "failed" as const } : step,
          )
        : stepsOfTheTurn;
    default:
      return stepsOfTheTurn;
  }
}

function startsWork(event: HookEvent): boolean {
  return event.name === "beforeSubmitPrompt" || event.name === "preToolUse";
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: labelOfTool(step.toolName), status: step.status }));
}

export function toolInUseOf(steps: readonly ToolStep[]): string {
  const running = steps.findLast((step) => step.status === "in_progress");
  return running === undefined ? "" : labelOfTool(running.toolName);
}

export function runningSubagentsOf(steps: readonly ToolStep[]): number {
  return steps.filter(
    (step) => step.status === "in_progress" && step.toolName === toolThatRunsASubagent,
  ).length;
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
