import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  subagents: ReadonlySet<string>;
  prompts: readonly string[];
}

const eventThatStartsASession = "UserPromptSubmit";
const eventThatEndsASession = "SessionEnd";
const eventsThatEndASubagent = new Set([
  "SubagentStop",
  "StopFailure",
  "StopCancelled",
  "SessionEnd",
]);
const notificationsThatNeedYou = new Set(["permission_prompt", "elicitation_dialog"]);
const notificationOfAnIdleSession = "idle_prompt";
const reasonOfACompletedTurn = "end_turn";
const mostSessionsKept = 64;
const keptPromptCount = 8;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #parentsOfSubagents = new Map<string, string>();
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
    if (event.isInsideASubagent) {
      this.#observeASubagent(event);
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
    this.#places.place(event.sessionIdentifier, event.terminal);
    const turnEnd = turnEndOf(event, session);
    const status = turnEnd ?? statusAfter(event, session.status);
    const steps = stepsAfter(
      event,
      session.steps,
      isFinished(session.status),
      turnEnd !== undefined,
    );
    const subagents = this.#subagentsAfter(event, session, turnEnd !== undefined);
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
      prompts: promptsAfter(event, session.prompts),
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

  #observeASubagent(event: HookEvent): void {
    const parentIdentifier = this.#parentsOfSubagents.get(event.sessionIdentifier);
    if (parentIdentifier === undefined || !eventsThatEndASubagent.has(event.name)) {
      return;
    }
    this.#parentsOfSubagents.delete(event.sessionIdentifier);
    const parent = this.#sessions.get(parentIdentifier);
    if (parent === undefined) {
      return;
    }
    const subagents = new Set(parent.subagents);
    subagents.delete(event.sessionIdentifier);
    this.#sessions.set(parentIdentifier, { ...parent, subagents });
    this.#host.reportSubagents(parentIdentifier, subagents.size);
  }

  #subagentsAfter(
    event: HookEvent,
    session: TrackedSession,
    endsTheTurn: boolean,
  ): ReadonlySet<string> {
    if (endsTheTurn) {
      this.#forgetSubagentsOf(session);
      return session.subagents.size === 0 ? session.subagents : new Set();
    }
    const child = event.subagentIdentifier;
    if (event.name !== "SubagentStart" || child === undefined || isFinished(session.status)) {
      return session.subagents;
    }
    this.#parentsOfSubagents.set(child, event.sessionIdentifier);
    return new Set([...session.subagents, child]);
  }

  #forgetSubagentsOf(session: TrackedSession): void {
    for (const child of session.subagents) {
      this.#parentsOfSubagents.delete(child);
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
      prompts: [],
    };
  }

  #close(sessionIdentifier: string): void {
    this.#names.forget(sessionIdentifier);
    this.#places.forget(sessionIdentifier);
    const session = this.#sessions.get(sessionIdentifier);
    if (session !== undefined) {
      this.#forgetSubagentsOf(session);
      this.#sessions.delete(sessionIdentifier);
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function turnEndOf(event: HookEvent, session: TrackedSession): SessionStatus | undefined {
  if (isAnEarlierTurn(event.promptIdentifier, session.prompts)) {
    return undefined;
  }
  switch (event.name) {
    case "Stop":
      return event.reason === reasonOfACompletedTurn ? "completed" : undefined;
    case "StopCancelled":
      return "completed";
    case "StopFailure":
      return "failed";
    case "Notification":
      if (event.notificationType !== notificationOfAnIdleSession) {
        return undefined;
      }
      return session.status === "failed" ? "failed" : "completed";
    default:
      return undefined;
  }
}

function isAnEarlierTurn(
  promptIdentifier: string | undefined,
  prompts: readonly string[],
): boolean {
  return (
    promptIdentifier !== undefined &&
    prompts.includes(promptIdentifier) &&
    prompts.at(-1) !== promptIdentifier
  );
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  switch (event.name) {
    case "UserPromptSubmit":
    case "PreToolUse":
      return "working";
    case "PostToolUse":
    case "PostToolUseFailure":
    case "PermissionDenied":
    case "SubagentStart":
      return isFinished(status) ? status : "working";
    case "Notification":
      return notificationsThatNeedYou.has(event.notificationType ?? "") && !isFinished(status)
        ? "requires_action"
        : status;
    default:
      return status;
  }
}

function promptsAfter(event: HookEvent, prompts: readonly string[]): readonly string[] {
  const prompt = event.promptIdentifier;
  if (event.name !== eventThatStartsASession || prompt === undefined || prompts.at(-1) === prompt) {
    return prompts;
  }
  return [...prompts.filter((earlier) => earlier !== prompt), prompt].slice(-keptPromptCount);
}
