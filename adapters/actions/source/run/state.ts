import type { RunSummary } from "./summary.ts";

export type RunState = "running" | "approval" | "passed" | "failed" | "dropped";

const running = new Set(["queued", "requested", "pending", "in_progress"]);
const passed = new Set(["success", "neutral"]);
const failed = new Set(["failure", "timed_out", "startup_failure"]);
const dropped = new Set(["cancelled", "skipped", "stale"]);

export function stateOf(run: Pick<RunSummary, "status" | "conclusion">): RunState | undefined {
  if (running.has(run.status)) {
    return "running";
  }
  if (run.status === "waiting" || run.conclusion === "action_required") {
    return "approval";
  }
  if (run.status !== "completed") {
    return undefined;
  }
  if (passed.has(run.conclusion)) {
    return "passed";
  }
  if (failed.has(run.conclusion)) {
    return "failed";
  }
  return dropped.has(run.conclusion) ? "dropped" : undefined;
}

export function isFinished(state: RunState): boolean {
  return state === "passed" || state === "failed" || state === "dropped";
}
