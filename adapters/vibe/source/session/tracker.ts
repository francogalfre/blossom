import { type Host, SessionNames, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  subagents: ReadonlySet<string>;
  placedTerminal: string | undefined;
}

const eventThatStartsASession = "pre_agent";
const eventThatEndsASession = "session_end";
const eventThatEndsATurn = "post_agent";
const eventOfANotification = "notification";
const endsOfATurn = new Map<string, SessionStatus>([
  ["turn_completed", "completed"],
  ["turn_failed", "failed"],
]);
const notificationsThatNeedYou = new Set(["approval_requested", "question_asked"]);
const eventsOfWork = new Set(["pre_tool", "post_tool", "pre_llm"]);
const mostSessionsKept = 64;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #processExists: (processIdentifier: number) => boolean;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#names = new SessionNames(host);
    this.#processExists = processExists;
  }

  observe(event: HookEvent): void {
    if (event.parentIdentifier !== undefined) {
      this.#observeASubagent(event, event.parentIdentifier);
      return;
    }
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
    const turnEnd =
      event.name === eventOfANotification
        ? endsOfATurn.get(event.notificationType ?? "")
        : undefined;
    const status = turnEnd ?? statusAfter(event, session.status);
    const steps = stepsAfter(
      event,
      session.steps,
      isFinished(session.status),
      turnEnd !== undefined,
    );
    const subagents =
      turnEnd !== undefined && session.subagents.size > 0 ? new Set<string>() : session.subagents;
    const placedTerminal =
      event.terminal === undefined ? session.placedTerminal : JSON.stringify(event.terminal);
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
      placedTerminal,
    });
    if (event.terminal !== undefined && placedTerminal !== session.placedTerminal) {
      this.#host.placeSession?.(event.sessionIdentifier, event.terminal);
    }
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

  #observeASubagent(event: HookEvent, parentIdentifier: string): void {
    const parent = this.#sessions.get(parentIdentifier);
    if (parent === undefined || isFinished(parent.status)) {
      return;
    }
    const subagents = new Set(parent.subagents);
    if (event.name === eventThatStartsASession) {
      subagents.add(event.sessionIdentifier);
    }
    if (event.name === eventThatEndsATurn || event.name === eventThatEndsASession) {
      subagents.delete(event.sessionIdentifier);
    }
    const status = subagentStatusAfter(event, parent.status);
    this.#sessions.set(parentIdentifier, { ...parent, status, subagents });
    if (status !== parent.status) {
      this.#host.updateSession(parentIdentifier, status);
    }
    if (subagents.size !== parent.subagents.size) {
      this.#host.reportSubagents(parentIdentifier, subagents.size);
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
      placedTerminal: undefined,
    };
  }

  #close(sessionIdentifier: string): void {
    this.#names.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function needsYou(event: HookEvent): boolean {
  return (
    event.name === eventOfANotification &&
    notificationsThatNeedYou.has(event.notificationType ?? "")
  );
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "pre_agent":
    case "pre_tool":
    case "pre_llm":
      return "working";
    case "post_tool":
      return isFinished(status) ? status : "working";
    default:
      return needsYou(event) && !isFinished(status) ? "requires_action" : status;
  }
}

function subagentStatusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  if (needsYou(event)) {
    return "requires_action";
  }
  return status === "requires_action" && eventsOfWork.has(event.name) ? "working" : status;
}
