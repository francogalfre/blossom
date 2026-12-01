import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import type { Host, SessionStatus } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { withEveryCharacterVisible } from "../hook/visible.ts";
import { PendingPermissions } from "../permission/pending.ts";
import { toolInUseAfter } from "./activity.ts";

interface TrackedSession {
  status: SessionStatus;
  openQuestion: { subagentIdentifier: string | undefined } | undefined;
}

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
  readonly #permissions: PendingPermissions;

  constructor(host: Host, agentIdentifier: string) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#permissions = new PendingPermissions(host);
  }

  observe(event: HookEvent): void {
    this.#permissions.withdrawSettledBy(event);
    if (event.name === "SessionEnd") {
      this.#close(event.sessionIdentifier);
      return;
    }

    const known = this.#sessions.get(event.sessionIdentifier);
    if (known === undefined && event.name === "SessionStart") {
      return;
    }
    const session = known ?? this.#start(event);
    const nextSession = sessionAfter(event, session);
    this.#sessions.set(event.sessionIdentifier, nextSession);
    if (nextSession.status !== session.status) {
      this.#host.updateSession(event.sessionIdentifier, nextSession.status);
    }
    const activity = nextSession.status === "working" ? toolInUseAfter(event) : undefined;
    if (activity !== undefined) {
      this.#host.reportActivity(event.sessionIdentifier, activity);
    }
  }

  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    return isQuestionTool(event.toolName)
      ? Promise.resolve(undefined)
      : this.#permissions.request(event, abandoned);
  }

  #start(event: HookEvent): TrackedSession {
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    const title = folderTitle(event.workingDirectory);
    if (title !== undefined) {
      this.#host.nameSession(event.sessionIdentifier, title);
    }
    return { status: "working", openQuestion: undefined };
  }

  #close(sessionIdentifier: string): void {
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

function sessionAfter(event: HookEvent, session: TrackedSession): TrackedSession {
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

function statusAfter(event: HookEvent, status: SessionStatus): SessionStatus {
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

function statusAfterNotification(
  notificationType: string | undefined,
  status: SessionStatus,
): SessionStatus {
  switch (notificationType) {
    case "permission_prompt":
    case "elicitation_dialog":
      return "requires_action";
    case "idle_prompt":
      return status === "failed" ? status : "completed";
    default:
      return status;
  }
}
