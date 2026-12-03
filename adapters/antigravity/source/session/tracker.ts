import {
  type Host,
  SessionNames,
  SessionPlaces,
  type SessionStatus,
  type SessionTerminal,
} from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { endsTheTurn, planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
}

const eventThatStartsASession = "PreInvocation";
const eventThatFindsTheTerminal = "SessionStart";
const toolThatAsksYou = "ask_question";
const mostSessionsKept = 64;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #places: SessionPlaces;
  readonly #terminalsBeforeTheStart = new Map<string, SessionTerminal>();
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
    if (event.name === eventThatFindsTheTerminal) {
      this.#keepUntilTheStart(event);
      return;
    }
    const session = this.#sessions.get(event.sessionIdentifier) ?? this.#startedBy(event);
    if (session === undefined) {
      return;
    }
    this.#names.observe(event.sessionIdentifier, {
      folder: event.folder,
      promptTitle: event.name === eventThatStartsASession ? event.promptTitle : undefined,
    });
    this.#places.place(
      event.sessionIdentifier,
      event.terminal ?? this.#terminalsBeforeTheStart.get(event.sessionIdentifier),
    );
    this.#terminalsBeforeTheStart.delete(event.sessionIdentifier);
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
    if (steps !== session.steps) {
      this.#host.reportPlan(event.sessionIdentifier, planOf(steps));
    }
    const toolInUse = toolInUseOf(steps);
    const isToolInUseForgotten = status !== session.status && toolInUse !== "";
    if (
      status === "working" &&
      (toolInUse !== toolInUseOf(session.steps) || isToolInUseForgotten)
    ) {
      this.#host.reportActivity(event.sessionIdentifier, toolInUse);
    }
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

  #keepUntilTheStart(event: HookEvent): void {
    if (event.terminal === undefined) {
      return;
    }
    this.#terminalsBeforeTheStart.delete(event.sessionIdentifier);
    this.#terminalsBeforeTheStart.set(event.sessionIdentifier, event.terminal);
    if (this.#terminalsBeforeTheStart.size > mostSessionsKept) {
      const longestWaiting = this.#terminalsBeforeTheStart.keys().next().value;
      if (longestWaiting !== undefined) {
        this.#terminalsBeforeTheStart.delete(longestWaiting);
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
  if (endsTheTurn(event)) {
    return event.hasFailed ? "failed" : "completed";
  }
  switch (event.name) {
    case "PreInvocation":
      return "working";
    case "PreToolUse":
      return event.toolName === toolThatAsksYou ? "requires_action" : "working";
    case "PostToolUse":
      return isFinished(status) ? status : "working";
    default:
      return status;
  }
}
