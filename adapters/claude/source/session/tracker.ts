import { homedir } from "node:os";
import { basename, resolve } from "node:path";
import type { Host, SessionStatus } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { withEveryCharacterVisible } from "../hook/visible.ts";
import { PendingPermissions } from "../permission/pending.ts";

interface TrackedSession {
  status: SessionStatus;
  openQuestion: { subagentIdentifier: string | undefined } | undefined;
  processIdentifier: number | undefined;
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
  readonly #processExists: (processIdentifier: number) => boolean;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#permissions = new PendingPermissions(host);
    this.#processExists = processExists;
  }

  observe(event: HookEvent): void {
    this.#permissions.withdrawSettledBy(event);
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
      this.#host.updateSession(event.sessionIdentifier, nextSession.status);
    }
  }

  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    return raisesARequest(event)
      ? this.#permissions.request(event, abandoned)
      : Promise.resolve(undefined);
  }

  closeSessionsWhoseProcessIsGone(): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        session.processIdentifier !== undefined &&
        !this.#processExists(session.processIdentifier)
      ) {
        this.#permissions.withdrawEveryRequestOf(sessionIdentifier);
        this.#close(sessionIdentifier);
      }
    }
  }

  #startedBy(event: HookEvent): TrackedSession | undefined {
    if (!startsASession(event)) {
      return undefined;
    }
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    const title = folderTitle(event.workingDirectory);
    if (title !== undefined) {
      this.#host.nameSession(event.sessionIdentifier, title);
    }
    return { status: "working", openQuestion: undefined, processIdentifier: undefined };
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

function startsASession(event: HookEvent): boolean {
  return raisesARequest(event) || statusAfter(event, undefined) !== undefined;
}

function raisesARequest(event: HookEvent): boolean {
  return (
    event.name === "PermissionRequest" &&
    event.toolName !== undefined &&
    !isQuestionTool(event.toolName)
  );
}

function sessionAfter(event: HookEvent, session: TrackedSession): TrackedSession {
  const processIdentifier = event.processIdentifier ?? session.processIdentifier;
  if (isQuestion(event)) {
    return {
      status: "requires_action",
      openQuestion: { subagentIdentifier: event.subagentIdentifier },
      processIdentifier,
    };
  }
  if (isFromAnotherThreadThanTheQuestion(event, session)) {
    return { ...session, processIdentifier };
  }
  const status = statusAfter(event, session.status);
  return {
    status,
    openQuestion: status === "requires_action" ? session.openQuestion : undefined,
    processIdentifier,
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
