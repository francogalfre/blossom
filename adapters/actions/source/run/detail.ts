import type { Stage, StageStatus } from "@blossom/adapter";

export interface Job {
  name: string;
  status: string;
  conclusion: string;
}

export const detailFields = "databaseId,attempt,status,conclusion,jobs";

const passed = new Set(["success", "neutral"]);
const failed = new Set(["failure", "timed_out", "startup_failure"]);

export function readJobs(output: string): Job[] {
  const parsed: unknown = JSON.parse(output);
  const jobs = typeof parsed === "object" && parsed !== null ? Reflect.get(parsed, "jobs") : null;
  if (!Array.isArray(jobs)) {
    throw new TypeError("gh run view did not print the jobs of the run");
  }
  return jobs.filter(isJob);
}

export function stagesOf(jobs: Job[]): Stage[] {
  return jobs.map((job) => ({ name: job.name, status: stageStatusOf(job) }));
}

export function waitingJobsOf(jobs: Job[]): string[] {
  return jobs.filter((job) => job.status === "waiting").map((job) => job.name);
}

function stageStatusOf(job: Job): StageStatus {
  if (job.status === "in_progress") {
    return "in_progress";
  }
  if (job.status !== "completed") {
    return "pending";
  }
  if (passed.has(job.conclusion)) {
    return "completed";
  }
  return failed.has(job.conclusion) ? "failed" : "skipped";
}

function isJob(value: unknown): value is Job {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const job = value as Record<string, unknown>;
  return (
    typeof job.name === "string" &&
    typeof job.status === "string" &&
    typeof job.conclusion === "string"
  );
}
