import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { type Host, type SessionStatus, withEveryCharacterVisible } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, runningSubagentsOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
}

const eventThatStartsASession = "beforeSubmitPrompt";
const mostSessionsKept = 64;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #processExists: (processIdentifier: number) => boolean;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#processExists = processExists;
  }

  observe(event: HookEvent): void {
    if (event.name === "sessionEnd") {
      this.#close(event.sessionIdentifier);
      return;
    }
    const session = this.#sessions.get(event.sessionIdentifier) ?? this.#startedBy(event);
    if (session === undefined) {
      return;
    }
    const status = statusAfter(event, session.status);
    const steps = stepsAfter(event, session.steps, isFinished(session.status));
    this.#sessions.delete(event.sessionIdentifier);
    this.#sessions.set(event.sessionIdentifier, {
      status,
      processIdentifier:
        event.processIdentifier !== undefined &&
        event.processIdentifier === session.lastReportedProcess
          ? event.processIdentifier
          : session.processIdentifier,
      lastReportedProcess: event.processIdentifier ?? session.lastReportedProcess,
      steps,
    });
    if (status !== session.status) {
      this.#host.updateSession(event.sessionIdentifier, status);
    }
    this.#reportWork(event.sessionIdentifier, session.steps, steps, status);
  }

  closeSessionsWhoseProcessIsGone(): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        session.processIdentifier !== undefined &&
        !this.#processExists(session.processIdentifier)
      ) {
        this.#close(sessionIdentifier);
      }
    }
  }

  #startedBy(event: HookEvent): TrackedSession | undefined {
    if (event.name !== eventThatStartsASession) {
      return undefined;
    }
    if (this.#sessions.size >= mostSessionsKept) {
      const leastRecentlyActive = this.#sessions.keys().next().value;
      if (leastRecentlyActive !== undefined) {
        this.#close(leastRecentlyActive);
      }
    }
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    const folder = folderTitle(event.folder);
    if (folder !== undefined) {
      this.#host.nameSession(event.sessionIdentifier, folder);
      this.#host.reportContext(event.sessionIdentifier, [folder]);
    }
    return {
      status: "working",
      processIdentifier: undefined,
      lastReportedProcess: undefined,
      steps: [],
    };
  }

  #reportWork(
    sessionIdentifier: string,
    before: readonly ToolStep[],
    after: readonly ToolStep[],
    status: SessionStatus,
  ): void {
    if (after === before) {
      return;
    }
    this.#host.reportPlan(sessionIdentifier, planOf(after));
    if (status === "working" && toolInUseOf(after) !== toolInUseOf(before)) {
      this.#host.reportActivity(sessionIdentifier, toolInUseOf(after));
    }
    if (runningSubagentsOf(after) !== runningSubagentsOf(before)) {
      this.#host.reportSubagents(sessionIdentifier, runningSubagentsOf(after));
    }
  }

  #close(sessionIdentifier: string): void {
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function folderTitle(folder: string | undefined): string | undefined {
  if (folder === undefined || resolve(folder) === homedir()) {
    return undefined;
  }
  const name = basename(resolve(folder));
  return name === "" ? undefined : withEveryCharacterVisible(name);
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "beforeSubmitPrompt":
    case "preToolUse":
      return "working";
    case "postToolUse":
    case "postToolUseFailure":
      return isFinished(status) ? status : "working";
    case "stop":
      return event.status === "error" ? "failed" : "completed";
    default:
      return status;
  }
}
