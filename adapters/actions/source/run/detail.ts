import type { Stage, StageStatus } from "@blossom/adapter";

export interface Job {
  name: string;
  status: string;
  conclusion: string;
}

export interface RunDetail {
  databaseId: number;
  attempt: number;
  status: string;
  conclusion: string;
  jobs: Job[];
}

export const detailFields = "databaseId,attempt,status,conclusion,jobs";

const passed = new Set(["success", "neutral"]);
const failed = new Set(["failure", "timed_out", "startup_failure"]);

export function readDetail(output: string): RunDetail {
  const parsed: unknown = JSON.parse(output);
  if (typeof parsed !== "object" || parsed === null) {
    throw new TypeError("gh run view did not print a run");
  }
  const run = parsed as Record<string, unknown>;
  const { databaseId, attempt, status, conclusion, jobs } = run;
  if (
    !Number.isSafeInteger(databaseId) ||
    !Number.isSafeInteger(attempt) ||
    typeof status !== "string" ||
    typeof conclusion !== "string" ||
    !Array.isArray(jobs)
  ) {
    throw new TypeError("gh run view did not print the jobs of the run");
  }
  return {
    databaseId: databaseId as number,
    attempt: attempt as number,
    status,
    conclusion,
    jobs: jobs.filter(isJob),
  };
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
