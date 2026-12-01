import type { PlanEntry, PlanEntryStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

export interface ToolStep {
  toolUseIdentifier: string | undefined;
  toolName: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;
const eventsThatEndEveryCall = new Set(["PostToolBatch", "Stop", "StopFailure"]);

export function stepsAfter(event: HookEvent, steps: readonly ToolStep[]): readonly ToolStep[] {
  if (event.subagentIdentifier !== undefined) {
    return steps;
  }
  if (event.name === "UserPromptSubmit") {
    return [];
  }
  if (event.name === "PreToolUse" && event.toolName !== undefined) {
    const started: ToolStep = {
      toolUseIdentifier: event.toolUseIdentifier,
      toolName: event.toolName,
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
  if (eventsThatEndEveryCall.has(event.name)) {
    return steps.map((step) =>
      step.status === "in_progress" ? { ...step, status: "failed" } : step,
    );
  }
  return steps;
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: step.toolName, status: step.status }));
}

function withCallEnded(
  steps: readonly ToolStep[],
  event: HookEvent,
  status: PlanEntryStatus,
): readonly ToolStep[] {
  const position = steps.findIndex(
    (step) => step.status === "in_progress" && isTheCallOf(event, step),
  );
  if (position === -1) {
    return steps;
  }
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}

function isTheCallOf(event: HookEvent, step: ToolStep): boolean {
  return event.toolUseIdentifier !== undefined && step.toolUseIdentifier !== undefined
    ? event.toolUseIdentifier === step.toolUseIdentifier
    : event.toolName === step.toolName;
}
