import { expect, test } from "bun:test";
import { readDetail, stagesOf, waitingJobsOf } from "../source/run/detail.ts";
import { stateOf } from "../source/run/state.ts";
import { readSummaries } from "../source/run/summary.ts";
import { fixture } from "./recorded.ts";

async function recordedRun(name: string): Promise<{ state: string | undefined; stages: string[] }> {
  const view = await fixture(`view/${name}`);
  const run = readDetail(view);
  return {
    state: stateOf(run),
    stages: stagesOf(run.jobs).map((stage) => `${stage.name}: ${stage.status}`),
  };
}

test("a run in progress has a stage that works among the ones that passed", async () => {
  expect(await recordedRun("running")).toEqual({
    state: "running",
    stages: [
      "lol-html cargo test: completed",
      "cargo miri test: in_progress",
      "cargo clippy: completed",
      "mordant: completed",
    ],
  });
});

test("a run that passed has every stage completed", async () => {
  expect(await recordedRun("passed")).toEqual({
    state: "passed",
    stages: ["verify: completed"],
  });
});

test("a run that failed keeps its stages in the order gh lists them", async () => {
  expect(await recordedRun("failed")).toEqual({
    state: "failed",
    stages: [
      "Unit tests (shard 4/4): completed",
      "Unit tests (shard 1/4): completed",
      "Unit tests (shard 2/4): failed",
      "Unit tests (shard 3/4): completed",
      "test (1): failed",
      "coveralls: skipped",
    ],
  });
});

test("a run that failed before any step ran still has its stage", async () => {
  expect(await recordedRun("blocked")).toEqual({
    state: "failed",
    stages: ["verify: failed"],
  });
});

test("a run cancelled in github is dropped and its unfinished stages are skipped", async () => {
  expect(await recordedRun("cancelled")).toEqual({
    state: "dropped",
    stages: [
      "cargo clippy: skipped",
      "cargo miri test: skipped",
      "lol-html cargo test: completed",
      "mordant: skipped",
    ],
  });
});

test("a run that waits for a review names the stage that waits", async () => {
  const view = await fixture("view/waiting");
  const { state, stages } = await recordedRun("waiting");

  expect(state).toBe("approval");
  expect(stages).toHaveLength(17);
  expect(stages.filter((stage) => stage.endsWith(": completed"))).toHaveLength(15);
  expect(stages.slice(-2)).toEqual([
    "Potentially publish release: pending",
    "Prepare preview tarball: skipped",
  ]);
  expect(waitingJobsOf(readDetail(view).jobs)).toEqual(["Potentially publish release"]);
});

test("a run whose workflows wait for a maintainer needs an approval", async () => {
  const summaries = readSummaries(await fixture("list/approval"));

  expect(summaries.map(stateOf)).toEqual(["approval", "approval"]);
});

test("the list of runs keeps what it can read and drops the rest", () => {
  const summaries = readSummaries(
    JSON.stringify([
      {
        databaseId: 1,
        attempt: 1,
        status: "queued",
        conclusion: "",
        workflowName: "ci",
        headBranch: "main",
        url: "https://github.com/o/r/actions/runs/1",
      },
      {
        databaseId: "2",
        attempt: 1,
        status: "queued",
        conclusion: "",
        workflowName: "ci",
        headBranch: "main",
        url: "",
      },
      null,
    ]),
  );

  expect(summaries.map((summary) => summary.databaseId)).toEqual([1]);
  expect(() => readSummaries("{}")).toThrow();
  expect(() => readDetail("[]")).toThrow();
  expect(() => readDetail('{"databaseId":1}')).toThrow();
});

test("a status or a conclusion gh may add later is not guessed", () => {
  expect(stateOf({ status: "completed", conclusion: "something_new" })).toBeUndefined();
  expect(stateOf({ status: "something_new", conclusion: "" })).toBeUndefined();
});
