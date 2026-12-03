import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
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
  readonly #names: SessionNames;
  readonly #places: SessionPlaces;
  readonly #processExists: (processIdentifier: number) => boolean;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#names = new SessionNames(host);
    this.#places = new SessionPlaces(host);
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
    this.#names.observe(event.sessionIdentifier, { folder: event.folder });
    this.#places.place(event.sessionIdentifier, event.terminal);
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
    this.#names.forget(sessionIdentifier);
    this.#places.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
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
