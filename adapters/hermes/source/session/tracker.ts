import { type Host, SessionNames, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  runningSubagents: number;
  children: ReadonlySet<string>;
}

const eventThatStartsASession = "pre_llm_call";
const eventThatEndsASession = "on_session_finalize";
const eventThatEndsATurn = "on_session_end";
const eventThatAsks = "on_human_input_request";
const eventThatIsAnswered = "on_human_input_resolved";
const kindsThatNeedYou = new Set(["approval", "clarify", "sudo"]);
const mostSessionsKept = 64;
const mostChildrenKept = 64;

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
    if (this.#isAChild(event.sessionIdentifier)) {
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
      promptTitle: event.name === eventThatStartsASession ? event.promptTitle : undefined,
    });
    const turnEnd = turnEndOf(event);
    const status = turnEnd ?? statusAfter(event, session.status);
    const steps = stepsAfter(
      event,
      session.steps,
      isFinished(session.status),
      turnEnd !== undefined,
    );
    const runningSubagents = subagentsAfter(event, session.runningSubagents, turnEnd);
    const children =
      event.name === "subagent_start" && event.childSession !== undefined
        ? new Set([...session.children, event.childSession].slice(-mostChildrenKept))
        : session.children;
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
      runningSubagents,
      children,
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
    if (runningSubagents !== session.runningSubagents) {
      this.#host.reportSubagents(event.sessionIdentifier, runningSubagents);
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

  #isAChild(sessionIdentifier: string): boolean {
    for (const session of this.#sessions.values()) {
      if (session.children.has(sessionIdentifier)) {
        return true;
      }
    }
    return false;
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
      runningSubagents: 0,
      children: new Set(),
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

function turnEndOf(event: HookEvent): SessionStatus | undefined {
  if (event.name !== eventThatEndsATurn) {
    return undefined;
  }
  return event.hasTurnFailed ? "failed" : "completed";
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "pre_llm_call":
    case "pre_tool_call":
      return "working";
    case "post_tool_call":
    case eventThatIsAnswered:
      return isFinished(status) ? status : "working";
    case eventThatAsks:
      return kindsThatNeedYou.has(event.inputKind ?? "") && !isFinished(status)
        ? "requires_action"
        : status;
    default:
      return status;
  }
}

function subagentsAfter(
  event: HookEvent,
  runningSubagents: number,
  turnEnd: SessionStatus | undefined,
): number {
  if (turnEnd !== undefined) {
    return 0;
  }
  if (event.name === "subagent_start") {
    return runningSubagents + 1;
  }
  if (event.name === "subagent_stop") {
    return Math.max(0, runningSubagents - 1);
  }
  return runningSubagents;
}
