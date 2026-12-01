export interface RunSummary {
  databaseId: number;
  attempt: number;
  status: string;
  conclusion: string;
  workflowName: string;
  headBranch: string;
  url: string;
}

export const summaryFields = "databaseId,attempt,status,conclusion,workflowName,headBranch,url";

export function readSummaries(output: string): RunSummary[] {
  const parsed: unknown = JSON.parse(output);
  if (!Array.isArray(parsed)) {
    throw new TypeError("gh run list did not print a list");
  }
  return parsed.filter(isSummary);
}

function isSummary(value: unknown): value is RunSummary {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const run = value as Record<string, unknown>;
  return (
    Number.isSafeInteger(run.databaseId) &&
    Number.isSafeInteger(run.attempt) &&
    typeof run.status === "string" &&
    typeof run.conclusion === "string" &&
    typeof run.workflowName === "string" &&
    typeof run.headBranch === "string" &&
    typeof run.url === "string"
  );
}
