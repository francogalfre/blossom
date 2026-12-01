import type { Host, SessionStatus } from "@blossom/adapter";
import type { CommandRunner } from "./command/runner.ts";
import { detailFields, readJobs, stagesOf, waitingJobsOf } from "./run/detail.ts";
import { isFinished, type RunState, stateOf } from "./run/state.ts";
import { readSummaries, type RunSummary, summaryFields } from "./run/summary.ts";

export const serviceIdentifier = "actions";

const runsListedEachTime = 10;
const reviewOptionIdentifier = "review";

interface FollowedRun {
  attempt: number;
  stages: string;
  status: SessionStatus;
  isSettled: boolean;
  approval: AbortController | undefined;
}

export class RepositoryWatcher {
  readonly #repository: string;
  readonly #host: Host;
  readonly #command: CommandRunner;
  readonly #openInBrowser: (address: string) => void;
  readonly #followed = new Map<number, FollowedRun>();
  #finishedBeforeWatching: Set<number> | undefined;

  constructor(
    repository: string,
    host: Host,
    command: CommandRunner,
    openInBrowser: (address: string) => void,
  ) {
    this.#repository = repository;
    this.#host = host;
    this.#command = command;
    this.#openInBrowser = openInBrowser;
  }

  async poll(): Promise<void> {
    const summaries = readSummaries(
      await this.#command.run([
        "run",
        "list",
        "--repo",
        this.#repository,
        "--limit",
        String(runsListedEachTime),
        "--json",
        summaryFields,
      ]),
    );
    this.#finishedBeforeWatching ??= new Set(
      summaries.filter((summary) => !isLive(stateOf(summary))).map((summary) => summary.databaseId),
    );
    for (const summary of summaries.toReversed()) {
      await this.#follow(summary);
    }
  }

  async #follow(summary: RunSummary): Promise<void> {
    const state = stateOf(summary);
    if (state === undefined) {
      return;
    }
    const sessionId = `${this.#repository}/runs/${summary.databaseId}`;
    const followed = this.#followed.get(summary.databaseId);
    if (state === "dropped") {
      if (followed !== undefined) {
        followed.approval?.abort();
        this.#followed.delete(summary.databaseId);
        this.#host.closeSession(sessionId);
      }
      return;
    }

    const hasFinishedBeforeWatching =
      followed === undefined &&
      !isLive(state) &&
      this.#finishedBeforeWatching?.has(summary.databaseId) === true;
    if (hasFinishedBeforeWatching) {
      return;
    }
    const run =
      followed === undefined || followed.attempt !== summary.attempt
        ? this.#start(summary, sessionId, followed)
        : followed;
    if (run.isSettled) {
      return;
    }

    const jobs = readJobs(
      await this.#command.run([
        "run",
        "view",
        String(summary.databaseId),
        "--repo",
        this.#repository,
        "--json",
        detailFields,
      ]),
    );
    const stages = stagesOf(jobs);
    const reportedStages = JSON.stringify(stages);
    if (reportedStages !== run.stages) {
      run.stages = reportedStages;
      this.#host.updateStages(sessionId, stages);
    }

    if (state === "approval") {
      this.#askForApproval(run, sessionId, summary, waitingJobsOf(jobs));
      return;
    }
    run.approval?.abort();
    run.approval = undefined;
    this.#report(run, sessionId, statusOf(state));
    run.isSettled = isFinished(state);
  }

  #start(summary: RunSummary, sessionId: string, earlier: FollowedRun | undefined): FollowedRun {
    earlier?.approval?.abort();
    const run: FollowedRun = {
      attempt: summary.attempt,
      stages: "",
      status: "working",
      isSettled: false,
      approval: undefined,
    };
    this.#followed.set(summary.databaseId, run);
    this.#host.startSession({ sessionId, agentId: serviceIdentifier, url: summary.url });
    return run;
  }

  #askForApproval(
    run: FollowedRun,
    sessionId: string,
    summary: RunSummary,
    waitingJobs: string[],
  ): void {
    if (run.approval !== undefined) {
      return;
    }
    const approval = new AbortController();
    run.approval = approval;
    const what = waitingJobs.length === 0 ? "" : `${waitingJobs.join(", ")} of `;
    const request = {
      sessionId,
      toolCall: {
        toolCallId: `${sessionId}/attempts/${summary.attempt}`,
        title: `Run ${what}${summary.workflowName} on ${summary.headBranch} in ${this.#repository}`,
      },
      options: [
        { optionId: reviewOptionIdentifier, name: "Review in GitHub", kind: "allow_once" as const },
      ],
    };
    void this.#host.requestPermission(request, approval.signal).then((outcome) => {
      const isReviewed =
        outcome.outcome === "selected" && outcome.optionId === reviewOptionIdentifier;
      if (isReviewed && !approval.signal.aborted) {
        this.#openInBrowser(summary.url);
        this.#report(run, sessionId, "requires_action");
      }
    });
  }

  #report(run: FollowedRun, sessionId: string, status: SessionStatus): void {
    if (run.status !== status) {
      run.status = status;
      this.#host.updateSession(sessionId, status);
    }
  }
}

function isLive(state: RunState | undefined): boolean {
  return state === "running" || state === "approval";
}

function statusOf(state: "running" | "passed" | "failed"): SessionStatus {
  if (state === "running") {
    return "working";
  }
  return state === "passed" ? "completed" : "failed";
}
