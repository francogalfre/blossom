import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  subagents: ReadonlySet<string>;
}

const eventThatStartsASession = "message_submit";
const eventThatEndsASession = "session_end";
const eventOfAFailure = "session_error";
const eventOfIdleness = "session_idle";
const eventsThatEndATurn = new Set(["turn_end", eventOfIdleness, eventOfAFailure]);
const reasonsThatNeedYou = new Set(["approval", "user_input"]);
const statusOfAFailedTurn = "failed";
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
      promptTitle: event.name === eventThatStartsASession ? event.promptTitle : undefined,
    });
    this.#places.place(event.sessionIdentifier, event.terminal);
    const turnEnd = turnEndOf(event, session.status);
    const status = turnEnd ?? statusAfter(event, session.status);
    const steps = stepsAfter(
      event,
      session.steps,
      isFinished(session.status),
      turnEnd !== undefined,
    );
    const subagents = subagentsAfter(event, session.subagents);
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
      subagents,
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
    if (subagents.size !== session.subagents.size) {
      this.#host.reportSubagents(event.sessionIdentifier, subagents.size);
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
      subagents: new Set(),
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

function turnEndOf(event: HookEvent, status: SessionStatus): SessionStatus | undefined {
  if (!eventsThatEndATurn.has(event.name)) {
    return undefined;
  }
  if (event.name === eventOfIdleness && isFinished(status)) {
    return undefined;
  }
  return event.name === eventOfAFailure || event.turnStatus === statusOfAFailedTurn
    ? "failed"
    : "completed";
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "message_submit":
    case "session_busy":
    case "tool_call_before":
      return "working";
    case "tool_call_after":
      return isFinished(status) ? status : "working";
    case "waiting_for_user":
      return reasonsThatNeedYou.has(event.waitReason ?? "") && !isFinished(status)
        ? "requires_action"
        : status;
    default:
      return status;
  }
}

function subagentsAfter(event: HookEvent, subagents: ReadonlySet<string>): ReadonlySet<string> {
  const subagent = event.subagentIdentifier;
  if (subagent === undefined) {
    return subagents;
  }
  if (event.name === "subagent_spawn" && !subagents.has(subagent)) {
    return new Set([...subagents, subagent]);
  }
  if (event.name === "subagent_complete" && subagents.has(subagent)) {
    return new Set([...subagents].filter((running) => running !== subagent));
  }
  return subagents;
}
