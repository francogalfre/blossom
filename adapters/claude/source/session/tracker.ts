import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { type Host, type SessionStatus, withEveryCharacterVisible } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { type AskedQuestion, questionOf } from "../question/answer.ts";
import { PendingRequests } from "../request/pending.ts";
import { toolInUseAfter } from "./activity.ts";
import { planOf, type ToolStep, stepsAfter } from "./steps.ts";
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

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #requests: PendingRequests;
  readonly #processExists: (processIdentifier: number) => boolean;
  readonly #completionsThatWait = new Map<string, () => void>();
  readonly #millisecondsACompletionWaits: number;
  readonly #runAfter: RunAfter;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
    millisecondsACompletionWaits: number,
    runAfter: RunAfter,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#requests = new PendingRequests(host);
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
    const nextSession = sessionAfter(event, session);
    this.#sessions.set(event.sessionIdentifier, nextSession);
    if (nextSession.status !== session.status) {
      this.#stopWaitingToComplete(event.sessionIdentifier);
      if (waitsForATurnTheSessionStarts(event, nextSession)) {
        this.#completeAfterTheWait(event.sessionIdentifier);
      } else {
        this.#report(event.sessionIdentifier);
      }
    }
    const activity = nextSession.status === "working" ? toolInUseAfter(event) : undefined;
    if (activity !== undefined) {
      this.#host.reportActivity(event.sessionIdentifier, activity);
    }
    this.#reportWork(event.sessionIdentifier, session, nextSession);
  }

  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    const question = questionAskedIn(event);
    if (question !== undefined) {
      return this.#requests.askQuestion(event, question, abandoned);
    }
    return raisesAPermission(event)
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

  #startedBy(event: HookEvent): TrackedSession | undefined {
    if (!startsASession(event)) {
      return undefined;
    }
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    const folder = folderTitle(event.workingDirectory);
    if (folder !== undefined) {
      this.#host.nameSession(event.sessionIdentifier, folder);
      this.#host.reportContext(event.sessionIdentifier, [folder]);
    }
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

  #close(sessionIdentifier: string): void {
    this.#stopWaitingToComplete(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function folderTitle(workingDirectory: string | undefined): string | undefined {
  if (workingDirectory === undefined || resolve(workingDirectory) === homedir()) {
    return undefined;
  }
  const folder = basename(resolve(workingDirectory));
  return folder === "" ? undefined : withEveryCharacterVisible(folder);
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function startsASession(event: HookEvent): boolean {
  return raisesARequest(event) || statusAfter(event, undefined) !== undefined;
}

function raisesARequest(event: HookEvent): boolean {
  return raisesAPermission(event) || questionAskedIn(event) !== undefined;
}

function raisesAPermission(event: HookEvent): boolean {
  return (
    event.name === "PermissionRequest" &&
    event.toolName !== undefined &&
    !isQuestionTool(event.toolName)
  );
}

function questionAskedIn(event: HookEvent): AskedQuestion | undefined {
  return event.name === "PermissionRequest" && event.toolName === "AskUserQuestion"
    ? questionOf(event.toolInput)
    : undefined;
}

function waitsForATurnTheSessionStarts(event: HookEvent, session: TrackedSession): boolean {
  return (
    event.name === "Stop" &&
    session.status === "completed" &&
    session.hasASubagentStoppedSinceThePrompt
  );
}

function sessionAfter(event: HookEvent, session: TrackedSession): TrackedSession {
  return {
    ...session,
    ...statusAndQuestionAfter(event, session),
    processIdentifier: event.processIdentifier ?? session.processIdentifier,
    hasASubagentStoppedSinceThePrompt: hasASubagentStoppedSinceThePromptAfter(event, session),
    steps: stepsAfter(event, session.steps, isFinished(session.reportedStatus)),
    runningSubagents: subagentsAfter(event, session.runningSubagents),
  };
}

function statusAndQuestionAfter(
  event: HookEvent,
  session: TrackedSession,
): Pick<TrackedSession, "status" | "openQuestion"> {
  if (isQuestion(event)) {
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

function isQuestion(event: HookEvent): boolean {
  return event.name === "PreToolUse" && isQuestionTool(event.toolName);
}

function isQuestionTool(toolName: string | undefined): boolean {
  return toolName === "AskUserQuestion" || toolName === "ExitPlanMode";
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
