import { type Host, SessionNames, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  runningSubagents: number;
  placedTerminal: string | undefined;
}

const eventThatStartsASession = "UserPromptSubmit";
const eventThatEndsASession = "SessionEnd";
const toolThatAsksAQuestion = "AskUserQuestion";
const endsOfATurn = new Map<string, SessionStatus>([
  ["Stop", "completed"],
  ["Interrupt", "completed"],
  ["StopFailure", "failed"],
]);
const endsOfASubagentThatSendNoStop = new Set(["StopFailure", "Interrupt"]);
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
    const turnEnd = session.runningSubagents > 0 ? undefined : endsOfATurn.get(event.name);
    const status = turnEnd ?? statusAfter(event, session.status);
    const steps = stepsAfter(
      event,
      session.steps,
      isFinished(session.status),
      turnEnd !== undefined,
    );
    const runningSubagents = subagentsAfter(event, session.runningSubagents, turnEnd);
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
      runningSubagents,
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

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "UserPromptSubmit":
      return "working";
    case "PreToolUse":
      return event.toolName === toolThatAsksAQuestion ? "requires_action" : "working";
    case "PostToolUse":
    case "PostToolUseFailure":
    case "PermissionResult":
      return isFinished(status) ? status : "working";
    case "PermissionRequest":
      return isFinished(status) ? status : "requires_action";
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
  if (event.name === "SubagentStart") {
    return runningSubagents + 1;
  }
  if (event.name === "SubagentStop" || endsOfASubagentThatSendNoStop.has(event.name)) {
    return Math.max(0, runningSubagents - 1);
  }
  return runningSubagents;
}
