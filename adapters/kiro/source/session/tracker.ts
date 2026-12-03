import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { PendingRequests } from "../request/pending.ts";
import { planOf, subagentsRunningIn, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
}

const eventsThatStartASession = new Set(["UserPromptSubmit", "PermissionRequest"]);
const eventThatEndsASession = "SessionEnd";
const mostSessionsKept = 64;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #places: SessionPlaces;
  readonly #requests: PendingRequests;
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
    this.#requests = new PendingRequests(host);
    this.#processExists = processExists;
  }

  observe(event: HookEvent): void {
    this.#requests.settleBy(event);
    if (event.name === eventThatEndsASession) {
      this.#close(event.sessionIdentifier);
      return;
    }
    const session = this.#sessions.get(event.sessionIdentifier) ?? this.#startedBy(event);
    if (session === undefined) {
      return;
    }
    this.#names.observe(event.sessionIdentifier, {
      folder: event.folder,
      promptTitle: event.name === "UserPromptSubmit" ? event.promptTitle : undefined,
    });
    this.#places.place(event.sessionIdentifier, event.terminal);
    const steps = stepsAfter(event, session.steps, isFinished(session.status));
    this.#change(event.sessionIdentifier, session, {
      status: statusAfter(event, session.status),
      processIdentifier:
        event.processIdentifier !== undefined &&
        event.processIdentifier === session.lastReportedProcess
          ? event.processIdentifier
          : session.processIdentifier,
      lastReportedProcess: event.processIdentifier ?? session.lastReportedProcess,
      steps,
    });
  }

  async decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    if (event.toolName === undefined || !this.#sessions.has(event.sessionIdentifier)) {
      return undefined;
    }
    const answer = await this.#requests.requestPermission(event, event.toolName, abandoned);
    if (answer.decision === undefined && !answer.isSettledByKiro) {
      this.#leaveToTheTerminal(event.sessionIdentifier);
    }
    return answer.decision;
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
    if (!eventsThatStartASession.has(event.name)) {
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

  #leaveToTheTerminal(sessionIdentifier: string): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session !== undefined && session.status === "working") {
      this.#change(sessionIdentifier, session, { ...session, status: "requires_action" });
    }
  }

  #change(sessionIdentifier: string, before: TrackedSession, after: TrackedSession): void {
    this.#sessions.delete(sessionIdentifier);
    this.#sessions.set(sessionIdentifier, after);
    if (after.status !== before.status) {
      this.#host.updateSession(sessionIdentifier, after.status);
    }
    if (after.steps !== before.steps) {
      this.#host.reportPlan(sessionIdentifier, planOf(after.steps));
    }
    const toolInUse = toolInUseOf(after.steps);
    const isToolInUseForgotten = after.status !== before.status && toolInUse !== "";
    if (
      after.status === "working" &&
      (toolInUse !== toolInUseOf(before.steps) || isToolInUseForgotten)
    ) {
      this.#host.reportActivity(sessionIdentifier, toolInUse);
    }
    const runningSubagents = subagentsRunningIn(after.steps);
    if (runningSubagents !== subagentsRunningIn(before.steps)) {
      this.#host.reportSubagents(sessionIdentifier, runningSubagents);
    }
  }

  #close(sessionIdentifier: string): void {
    this.#requests.settleEverythingOf(sessionIdentifier);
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
    case "UserPromptSubmit":
    case "PreToolUse":
    case "PermissionRequest":
      return "working";
    case "PostToolUse":
      return isFinished(status) ? status : "working";
    case "Stop":
      return "completed";
    default:
      return status;
  }
}
