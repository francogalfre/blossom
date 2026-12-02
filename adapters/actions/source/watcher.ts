import type { Host, SessionStatus } from "@blossom/adapter";
import { CommandFailure } from "./command/failure.ts";
import type { CommandRunner } from "./command/runner.ts";
import { detailFields, readDetail, type RunDetail, stagesOf, waitingJobsOf } from "./run/detail.ts";
import { isFinished, type RunState, stateOf } from "./run/state.ts";
import { readSummaries, type RunSummary, summaryFields } from "./run/summary.ts";
import { withEveryCharacterVisible } from "./visible.ts";

export const serviceIdentifier = "actions";

const runsListedEachTime = 10;
const reviewOptionIdentifier = "review";

interface FollowedRun {
  summary: RunSummary;
  attempt: number;
  stages: string;
  status: SessionStatus;
  approval: AbortController | undefined;
}

export class RepositoryWatcher {
  readonly #repository: string;
  readonly #host: Host;
  readonly #command: CommandRunner;
  readonly #openInBrowser: (address: string) => void;
  readonly #followed = new Map<number, FollowedRun>();
  #finished: Set<string> | undefined;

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
    const listed = new Set(summaries.map(attemptOf));
    const finished =
      this.#finished ??
      new Set(summaries.filter((summary) => !isLive(stateOf(summary))).map(attemptOf));
    this.#finished = new Set([...finished].filter((attempt) => listed.has(attempt)));

    const listedRuns = new Set(summaries.map((summary) => summary.databaseId));
    const leftTheList = [...this.#followed.values()]
      .filter((run) => !listedRuns.has(run.summary.databaseId))
      .map((run) => run.summary);
    const failures: string[] = [];
    for (const summary of [...leftTheList, ...summaries.toReversed()]) {
      try {
        await this.#follow(summary);
      } catch (error) {
        const reason = error instanceof Error ? error.message : String(error);
        failures.push(`run ${summary.databaseId}: ${reason}`);
      }
    }
    if (failures.length > 0) {
      throw new Error(failures.join("; "));
    }
  }

  async #follow(summary: RunSummary): Promise<void> {
    const listedState = stateOf(summary);
    const followed = this.#followed.get(summary.databaseId);
    const isUnknown = followed === undefined || followed.attempt !== summary.attempt;
    const isNotWorthShowing =
      listedState === undefined ||
      listedState === "dropped" ||
      this.#finished?.has(attemptOf(summary)) === true;
    const sessionId = `${this.#repository}/runs/${summary.databaseId}`;
    if (isUnknown && isNotWorthShowing) {
      if (followed !== undefined && listedState === "dropped") {
        this.#forget(summary.databaseId);
        this.#host.closeSession(sessionId);
      }
      return;
    }

    const detail = await this.#view(summary.databaseId).catch((error: unknown) => {
      if (error instanceof CommandFailure && error.isNotFound) {
        this.#forget(summary.databaseId);
        this.#host.closeSession(sessionId);
      }
      throw error;
    });
    const state = stateOf(detail);
    if (state === "dropped") {
      this.#forget(summary.databaseId);
      if (followed !== undefined) {
        this.#host.closeSession(sessionId);
      }
      return;
    }
    if (state === undefined) {
      return;
    }
    const run =
      followed === undefined || followed.attempt !== detail.attempt
        ? this.#start(summary, detail.attempt, sessionId)
        : followed;
    run.summary = summary;

    const stages = stagesOf(detail.jobs);
    const reportedStages = JSON.stringify(stages);
    if (reportedStages !== run.stages) {
      run.stages = reportedStages;
      this.#host.updateStages(sessionId, stages);
    }

    if (state === "approval") {
      this.#askForApproval(run, sessionId, waitingJobsOf(detail.jobs));
      return;
    }
    run.approval?.abort();
    run.approval = undefined;
    this.#report(run, sessionId, statusOf(state));
    if (isFinished(state)) {
      this.#followed.delete(summary.databaseId);
      this.#finished?.add(attemptOf({ databaseId: summary.databaseId, attempt: detail.attempt }));
    }
  }

  async #view(databaseId: number): Promise<RunDetail> {
    const detail = readDetail(
      await this.#command.run([
        "run",
        "view",
        String(databaseId),
        "--repo",
        this.#repository,
        "--json",
        detailFields,
      ]),
    );
    if (detail.databaseId !== databaseId) {
      throw new Error(`gh run view printed run ${detail.databaseId}`);
    }
    return detail;
  }

  #start(summary: RunSummary, attempt: number, sessionId: string): FollowedRun {
    this.#forget(summary.databaseId);
    const run: FollowedRun = {
      summary,
      attempt,
      stages: "",
      status: "working",
      approval: undefined,
    };
    this.#followed.set(summary.databaseId, run);
    this.#host.startSession({ sessionId, agentId: serviceIdentifier, url: summary.url });
    this.#host.nameSession(
      sessionId,
      withEveryCharacterVisible(summary.workflowName),
      withEveryCharacterVisible(summary.headBranch),
      withEveryCharacterVisible(nameOf(this.#repository)),
    );
    return run;
  }

  #forget(databaseId: number): void {
    this.#followed.get(databaseId)?.approval?.abort();
    this.#followed.delete(databaseId);
  }

  #askForApproval(run: FollowedRun, sessionId: string, waitingJobs: string[]): void {
    if (run.approval !== undefined) {
      return;
    }
    const approval = new AbortController();
    run.approval = approval;
    const { workflowName, headBranch, url } = run.summary;
    const what = waitingJobs.length === 0 ? "" : `${waitingJobs.join(", ")} of `;
    const request = {
      sessionId,
      toolCall: {
        toolCallId: `${sessionId}/attempts/${run.attempt}`,
        title: withEveryCharacterVisible(
          `Run ${what}${workflowName} on ${headBranch} in ${this.#repository}`,
        ),
      },
      options: [
        { optionId: reviewOptionIdentifier, name: "Review in GitHub", kind: "allow_once" as const },
      ],
    };
    void this.#host.requestPermission(request, approval.signal).then((outcome) => {
      const isReviewed =
        outcome.outcome === "selected" && outcome.optionId === reviewOptionIdentifier;
      if (isReviewed && !approval.signal.aborted) {
        this.#openInBrowser(url);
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

function nameOf(repository: string): string {
  return repository.slice(repository.lastIndexOf("/") + 1);
}

function attemptOf(run: Pick<RunSummary, "databaseId" | "attempt">): string {
  return `${run.databaseId}/${run.attempt}`;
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
