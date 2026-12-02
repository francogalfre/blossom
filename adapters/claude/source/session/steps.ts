import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  toolUseIdentifier: string | undefined;
  toolName: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;
const longestToolNameTheHostCuts = 241;
const eventsThatEndEveryCall = new Set(["PostToolBatch", "Stop", "StopFailure"]);

export function stepsAfter(
  event: HookEvent,
  steps: readonly ToolStep[],
  isANewTurn: boolean,
): readonly ToolStep[] {
  if (event.subagentIdentifier !== undefined) {
    return steps;
  }
  if (event.name === "UserPromptSubmit") {
    return isANewTurn ? [] : steps;
  }
  if (event.name === "PreToolUse" && event.toolName !== undefined) {
    const started: ToolStep = {
      toolUseIdentifier: event.toolUseIdentifier,
      toolName: shortened(event.toolName),
      status: "in_progress",
    };
    return [...steps, started].slice(-keptStepCount);
  }
  if (event.name === "PostToolUse") {
    return withCallEnded(steps, event, "completed");
  }
  if (event.name === "PostToolUseFailure") {
    return withCallEnded(steps, event, "failed");
  }
  if (eventsThatEndEveryCall.has(event.name) || isIdle(event)) {
    return withEveryRunningCallFailed(steps);
  }
  return steps;
}

export function withEveryRunningCallFailed(steps: readonly ToolStep[]): readonly ToolStep[] {
  return steps.map((step) =>
    step.status === "in_progress" ? { ...step, status: "failed" } : step,
  );
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: step.toolName, status: step.status }));
}

function shortened(toolName: string): string {
  const kept: string[] = [];
  for (const character of toolName) {
    if (kept.length === longestToolNameTheHostCuts) {
      break;
    }
    kept.push(character);
  }
  return kept.join("");
}

function isIdle(event: HookEvent): boolean {
  return event.name === "Notification" && event.notificationType === "idle_prompt";
}

function withCallEnded(
  steps: readonly ToolStep[],
  event: HookEvent,
  status: PlanEntryStatus,
): readonly ToolStep[] {
  const isRunning = (step: ToolStep): boolean => step.status === "in_progress";
  const exactly = steps.findIndex(
    (step) =>
      isRunning(step) &&
      event.toolUseIdentifier !== undefined &&
      step.toolUseIdentifier === event.toolUseIdentifier,
  );
  const position =
    exactly !== -1
      ? exactly
      : steps.findIndex(
          (step) =>
            isRunning(step) &&
            (step.toolUseIdentifier === undefined || event.toolUseIdentifier === undefined) &&
            step.toolName === event.toolName,
        );
  if (position === -1) {
    return steps;
  }
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}
