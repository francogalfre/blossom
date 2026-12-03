import type { Host } from "../host.ts";
import type { SessionStatus } from "../protocol/session.ts";
import { SessionNames } from "../session/names.ts";
import { toolInUseAfter } from "./activity.ts";
import type { HookAgent } from "./agent.ts";
import type { HookDecision } from "./decision.ts";
import type { HookEvent } from "./event.ts";
import { PendingRequests } from "./pending.ts";
import { planOf, type ToolStep, stepsAfter, withEveryRunningCallFailed } from "./steps.ts";
import { subagentsAfter } from "./subagents.ts";

interface TrackedSession {
  status: SessionStatus;
  reportedStatus: SessionStatus;
  openQuestion: { subagentIdentifier: string | undefined } | undefined;
  processIdentifier: number | undefined;
  hasASubagentStoppedSinceThePrompt: boolean;
  steps: readonly ToolStep[];
  runningSubagents: ReadonlySet<string>;
}

type RunAfter = (milliseconds: number, callback: () => void) => () => void;

const eventsOfOneThread = new Set([
  "PreToolUse",
  "PostToolUse",
  "PostToolUseFailure",
  "PostToolBatch",
  "SubagentStart",
  "SubagentStop",
  "Stop",
]);

export class HookSessionTracker {
  readonly #host: Host;
  readonly #agent: HookAgent;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #requests: PendingRequests;
  readonly #processExists: (processIdentifier: number) => boolean;
  readonly #completionsThatWait = new Map<string, () => void>();
  readonly #placedTerminals = new Map<string, string>();
  readonly #millisecondsACompletionWaits: number;
  readonly #runAfter: RunAfter;

  constructor(
    host: Host,
    agent: HookAgent,
    processExists: (processIdentifier: number) => boolean,
    millisecondsACompletionWaits: number,
    runAfter: RunAfter,
  ) {
    this.#host = host;
    this.#agent = agent;
    this.#names = new SessionNames(host);
    this.#requests = new PendingRequests(host, agent.tools);
    this.#processExists = processExists;
    this.#millisecondsACompletionWaits = millisecondsACompletionWaits;
    this.#runAfter = runAfter;
  }

  observe(event: HookEvent): void {
    this.#requests.settleBy(event);
    if (event.name === "SessionEnd") {
      this.#close(event.sessionIdentifier);
      return;
    }

    const session = this.#sessions.get(event.sessionIdentifier) ?? this.#startedBy(event);
    if (session === undefined) {
      return;
    }
    this.#names.observe(event.sessionIdentifier, {
      folder: event.subagentIdentifier === undefined ? event.workingDirectory : undefined,
      promptTitle: event.name === "UserPromptSubmit" ? event.promptTitle : undefined,
    });
    this.#place(event);
    const nextSession = sessionAfter(this.#agent, event, session);
    this.#sessions.set(event.sessionIdentifier, nextSession);
    if (nextSession.status !== session.status) {
      this.#stopWaitingToComplete(event.sessionIdentifier);
      if (waitsForATurnTheSessionStarts(event, nextSession)) {
        this.#completeAfterTheWait(event.sessionIdentifier);
      } else {
        this.#report(event.sessionIdentifier);
      }
    }
    const activity =
      nextSession.status === "working" ? toolInUseAfter(this.#agent.tools, event) : undefined;
    if (activity !== undefined) {
      this.#host.reportActivity(event.sessionIdentifier, activity);
    }
    this.#reportWork(event.sessionIdentifier, session, nextSession);
  }

  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    const asked = this.#agent.requestIn?.(event);
    if (asked !== undefined) {
      return asked(this.#requests, abandoned);
    }
    return raisesAPermission(this.#agent, event)
      ? this.#requests.requestPermission(event, abandoned)
      : Promise.resolve(undefined);
  }

  closeSessionsWhoseProcessIsGone(): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        session.processIdentifier !== undefined &&
        !this.#processExists(session.processIdentifier)
      ) {
        this.#requests.settleEverythingOf(sessionIdentifier);
        this.#close(sessionIdentifier);
      }
    }
  }

  statusOf(sessionIdentifier: string): SessionStatus | undefined {
    return this.#sessions.get(sessionIdentifier)?.status;
  }

  endTheTurn(sessionIdentifier: string): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session === undefined) {
      return;
    }
    this.#requests.settleEverythingOf(sessionIdentifier);
    const nextSession: TrackedSession = {
      ...session,
      status: "completed",
      openQuestion: undefined,
      steps: withEveryRunningCallFailed(session.steps),
    };
    this.#sessions.set(sessionIdentifier, nextSession);
    this.#stopWaitingToComplete(sessionIdentifier);
    this.#report(sessionIdentifier);
    this.#reportWork(sessionIdentifier, session, nextSession);
  }

  #startedBy(event: HookEvent): TrackedSession | undefined {
    if (!startsASession(this.#agent, event)) {
      return undefined;
    }
    this.#host.startSession({
      sessionId: event.sessionIdentifier,
      agentId: this.#agent.identifier,
    });
    return {
      status: "working",
      reportedStatus: "working",
      openQuestion: undefined,
      processIdentifier: undefined,
      hasASubagentStoppedSinceThePrompt: false,
      steps: [],
      runningSubagents: new Set(),
    };
  }

  #reportWork(sessionIdentifier: string, before: TrackedSession, after: TrackedSession): void {
    if (after.steps !== before.steps) {
      this.#host.reportPlan(sessionIdentifier, planOf(after.steps));
    }
    if (after.runningSubagents.size !== before.runningSubagents.size) {
      this.#host.reportSubagents(sessionIdentifier, after.runningSubagents.size);
    }
  }

  #report(sessionIdentifier: string): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session !== undefined && session.status !== session.reportedStatus) {
      this.#sessions.set(sessionIdentifier, { ...session, reportedStatus: session.status });
      this.#host.updateSession(sessionIdentifier, session.status);
    }
  }

  #completeAfterTheWait(sessionIdentifier: string): void {
    const stopWaiting = this.#runAfter(this.#millisecondsACompletionWaits, () => {
      this.#completionsThatWait.delete(sessionIdentifier);
      this.#report(sessionIdentifier);
    });
    this.#completionsThatWait.set(sessionIdentifier, stopWaiting);
  }

  #stopWaitingToComplete(sessionIdentifier: string): void {
    this.#completionsThatWait.get(sessionIdentifier)?.();
    this.#completionsThatWait.delete(sessionIdentifier);
  }

  #place(event: HookEvent): void {
    if (event.terminal === undefined) {
      return;
    }
    const placed = JSON.stringify(event.terminal);
    if (this.#placedTerminals.get(event.sessionIdentifier) !== placed) {
      this.#placedTerminals.set(event.sessionIdentifier, placed);
      this.#host.placeSession?.(event.sessionIdentifier, event.terminal);
    }
  }

  #close(sessionIdentifier: string): void {
    this.#stopWaitingToComplete(sessionIdentifier);
    this.#names.forget(sessionIdentifier);
    this.#placedTerminals.delete(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function startsASession(agent: HookAgent, event: HookEvent): boolean {
  return raisesARequest(agent, event) || statusAfter(event, undefined) !== undefined;
}

function raisesARequest(agent: HookAgent, event: HookEvent): boolean {
  return raisesAPermission(agent, event) || agent.requestIn?.(event) !== undefined;
}

function raisesAPermission(agent: HookAgent, event: HookEvent): boolean {
  return (
    event.name === "PermissionRequest" &&
    event.toolName !== undefined &&
    !isQuestionTool(agent, event.toolName)
  );
}

function waitsForATurnTheSessionStarts(event: HookEvent, session: TrackedSession): boolean {
  return (
    event.name === "Stop" &&
    session.status === "completed" &&
    session.hasASubagentStoppedSinceThePrompt
  );
}

function sessionAfter(agent: HookAgent, event: HookEvent, session: TrackedSession): TrackedSession {
  return {
    ...session,
    ...statusAndQuestionAfter(agent, event, session),
    processIdentifier: event.processIdentifier ?? session.processIdentifier,
    hasASubagentStoppedSinceThePrompt: hasASubagentStoppedSinceThePromptAfter(event, session),
    steps: stepsAfter(agent.tools, event, session.steps, isFinished(session.reportedStatus)),
    runningSubagents: subagentsAfter(event, session.runningSubagents),
  };
}

function statusAndQuestionAfter(
  agent: HookAgent,
  event: HookEvent,
  session: TrackedSession,
): Pick<TrackedSession, "status" | "openQuestion"> {
  if (isQuestion(agent, event)) {
    return {
      status: "requires_action",
      openQuestion: { subagentIdentifier: event.subagentIdentifier },
    };
  }
  if (isFromAnotherThreadThanTheQuestion(event, session)) {
    return session;
  }
  const status = statusAfter(event, session.status);
  return {
    status,
    openQuestion: status === "requires_action" ? session.openQuestion : undefined,
  };
}

function hasASubagentStoppedSinceThePromptAfter(
  event: HookEvent,
  session: TrackedSession,
): boolean {
  switch (event.name) {
    case "UserPromptSubmit":
      return false;
    case "SubagentStop":
      return session.hasASubagentStoppedSinceThePrompt || Boolean(event.agentType);
    default:
      return session.hasASubagentStoppedSinceThePrompt;
  }
}

function isQuestion(agent: HookAgent, event: HookEvent): boolean {
  return event.name === "PreToolUse" && isQuestionTool(agent, event.toolName);
}

function isQuestionTool(agent: HookAgent, toolName: string | undefined): boolean {
  return toolName !== undefined && agent.questionTools?.has(toolName) === true;
}

function isFromAnotherThreadThanTheQuestion(event: HookEvent, session: TrackedSession): boolean {
  return (
    session.openQuestion !== undefined &&
    eventsOfOneThread.has(event.name) &&
    event.subagentIdentifier !== session.openQuestion.subagentIdentifier
  );
}

function statusAfter<Status extends SessionStatus | undefined>(
  event: HookEvent,
  status: Status,
): SessionStatus | Status {
  switch (event.name) {
    case "UserPromptSubmit":
    case "PreToolUse":
    case "PostToolUse":
    case "PostToolUseFailure":
    case "PostToolBatch":
      return "working";
    case "SubagentStart":
    case "SubagentStop":
      return event.agentType ? "working" : status;
    case "Stop":
      return event.hasRunningSubagent ? "working" : "completed";
    case "StopFailure":
      return "failed";
    case "Notification":
      return statusAfterNotification(event.notificationType, status);
    default:
      return status;
  }
}

function statusAfterNotification<Status extends SessionStatus | undefined>(
  notificationType: string | undefined,
  status: Status,
): SessionStatus | Status {
  switch (notificationType) {
    case "permission_prompt":
    case "elicitation_dialog":
      return "requires_action";
    case "idle_prompt":
      return status === "working" || status === "requires_action" ? "completed" : status;
    default:
      return status;
  }
}
