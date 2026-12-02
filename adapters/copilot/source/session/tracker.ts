import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import { type Host, type SessionStatus, withEveryCharacterVisible } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";
import { endsTheTurn, planOf, type ToolStep, stepsAfter, toolInUseOf } from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
  lastReportedProcess: number | undefined;
  steps: readonly ToolStep[];
  runningSubagents: number;
}

const eventThatStartsASession = "userPromptSubmitted";
const eventThatEndsASession = "sessionEnd";
const notificationsThatNeedYou = new Set(["permission_prompt", "elicitation_dialog"]);
const mostSessionsKept = 64;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #processExists: (processIdentifier: number) => boolean;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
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
    const status = statusAfter(event, session.status);
    const steps = stepsAfter(event, session.steps, isFinished(session.status));
    const runningSubagents = subagentsAfter(event, session.runningSubagents, session.status);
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
    const folder = folderTitle(event.folder);
    if (folder !== undefined) {
      this.#host.nameSession(event.sessionIdentifier, folder);
      this.#host.reportContext(event.sessionIdentifier, [folder]);
    }
    return {
      status: "working",
      processIdentifier: undefined,
      lastReportedProcess: undefined,
      steps: [],
      runningSubagents: 0,
    };
  }

  #close(sessionIdentifier: string): void {
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function folderTitle(folder: string | undefined): string | undefined {
  if (folder === undefined || resolve(folder) === homedir()) {
    return undefined;
  }
  const name = basename(resolve(folder));
  return name === "" ? undefined : withEveryCharacterVisible(name);
}

function isFinished(status: SessionStatus): boolean {
  return status === "completed" || status === "failed";
}

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
  if (endsTheTurn(event)) {
    return event.name === "errorOccurred" || status === "failed" ? "failed" : "completed";
  }
  switch (event.name) {
    case "userPromptSubmitted":
      return "working";
    case "preToolUse":
      return event.isInsideASubagent && isFinished(status) ? status : "working";
    case "postToolUse":
    case "postToolUseFailure":
    case "subagentStart":
    case "subagentStop":
      return isFinished(status) ? status : "working";
    case "notification":
      return notificationsThatNeedYou.has(event.notificationType ?? "") && !isFinished(status)
        ? "requires_action"
        : status;
    default:
      return status;
  }
}

function subagentsAfter(event: HookEvent, running: number, status: SessionStatus): number {
  if (endsTheTurn(event)) {
    return 0;
  }
  switch (event.name) {
    case "subagentStart":
      return isFinished(status) ? running : running + 1;
    case "subagentStop":
      return Math.max(0, running - 1);
    default:
      return running;
  }
}
