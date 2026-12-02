import { labelOfTool, type PlanEntry, type PlanEntryStatus } from "@blossom/adapter";

export interface ToolStep {
  toolIdentifier: string;
  toolName: string;
  status: PlanEntryStatus;
}

const keptStepCount = 50;

export function withStepStarted(
  steps: readonly ToolStep[],
  toolIdentifier: string,
  toolName: string,
): readonly ToolStep[] {
  return [...steps, { toolIdentifier, toolName, status: "in_progress" as const }].slice(
    -keptStepCount,
  );
}

export function withStepEnded(
  steps: readonly ToolStep[],
  toolIdentifier: string,
  hasSucceeded: boolean,
): readonly ToolStep[] {
  const position = steps.findIndex(
    (step) => step.status === "in_progress" && step.toolIdentifier === toolIdentifier,
  );
  if (position === -1) {
    return steps;
  }
  const status: PlanEntryStatus = hasSucceeded ? "completed" : "failed";
  return steps.map((step, index) => (index === position ? { ...step, status } : step));
}

export function withEveryStepEnded(steps: readonly ToolStep[]): readonly ToolStep[] {
  return steps.some((step) => step.status === "in_progress")
    ? steps.map((step) =>
        step.status === "in_progress" ? { ...step, status: "failed" as const } : step,
      )
    : steps;
}

export function planOf(steps: readonly ToolStep[]): PlanEntry[] {
  return steps.map((step) => ({ content: labelOfTool(step.toolName), status: step.status }));
}

export function toolInUseOf(steps: readonly ToolStep[]): string {
  const running = steps.findLast((step) => step.status === "in_progress");
  return running === undefined ? "" : labelOfTool(running.toolName);
}
