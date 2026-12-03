import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { PendingPermissions } from "../permission/pending.ts";

interface TrackedSession {
  status: SessionStatus;
  reportedStatus: SessionStatus;
  processIdentifier: number | undefined;
}

type RunAfter = (milliseconds: number, callback: () => void) => () => void;

const toolThatAsksTheUser = "request_user_input";
const kindOfARequestOfTheTurn = "sampling";
const kindThatDoesNotEndATurn = "background_compaction";

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #places: SessionPlaces;
  readonly #permissions: PendingPermissions;
  readonly #processExists: (processIdentifier: number) => boolean;
  readonly #failuresThatWait = new Map<string, () => void>();
  readonly #millisecondsAFailureWaits: number;
  readonly #runAfter: RunAfter;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
    millisecondsAFailureWaits: number,
    runAfter: RunAfter,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#names = new SessionNames(host);
    this.#places = new SessionPlaces(host);
    this.#permissions = new PendingPermissions(host);
    this.#processExists = processExists;
    this.#millisecondsAFailureWaits = millisecondsAFailureWaits;
    this.#runAfter = runAfter;
  }

  observe(event: HookEvent): void {
    this.#permissions.settleBy(event);
    if (event.name === "SessionEnd") {
      this.#close(event.sessionIdentifier);
      return;
    }
    const knownSession = this.#sessions.get(event.sessionIdentifier);
    const session =
      knownSession === undefined
        ? this.#startedBy(event)
        : this.#withoutAFailureThatWaits(event.sessionIdentifier, knownSession);
    if (session === undefined) {
      return;
    }
    this.#names.observe(event.sessionIdentifier, {
      folder: event.subagentIdentifier === undefined ? event.folder : undefined,
      promptTitle: event.name === "UserPromptSubmit" ? event.promptTitle : undefined,
    });
    this.#places.place(event.sessionIdentifier, event.terminal);
    this.#sessions.set(event.sessionIdentifier, {
      ...session,
      processIdentifier: event.processIdentifier ?? session.processIdentifier,
    });
    const status = statusAfter(event, session.status);
    this.#change(event.sessionIdentifier, status, { reportsAfterTheWait: status === "failed" });
  }

  async decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    this.observe(event);
    if (event.name !== "PermissionRequest" || event.toolName === undefined) {
      return undefined;
    }
    const decision = await this.#permissions.request(event, event.toolName, abandoned);
    if (decision === undefined && abandoned.aborted) {
      this.#change(event.sessionIdentifier, "requires_action", { reportsAfterTheWait: false });
    }
    return decision;
  }

  folderOf(sessionIdentifier: string): string | undefined {
    return this.#names.folderOf(sessionIdentifier);
  }

  closeSessionsWhoseProcessIsGone(): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        session.processIdentifier !== undefined &&
        !this.#processExists(session.processIdentifier)
      ) {
        this.#permissions.settleEverythingOf(sessionIdentifier);
        this.#close(sessionIdentifier);
      }
    }
  }

  #startedBy(event: HookEvent): TrackedSession | undefined {
    if (!raisesARequest(event) && statusAfter(event, undefined) === undefined) {
      return undefined;
    }
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    return { status: "working", reportedStatus: "working", processIdentifier: undefined };
  }

  #change(
    sessionIdentifier: string,
    status: SessionStatus,
    { reportsAfterTheWait }: { reportsAfterTheWait: boolean },
  ): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session === undefined || session.status === status) {
      return;
    }
    this.#sessions.set(sessionIdentifier, { ...session, status });
    this.#stopWaitingToFail(sessionIdentifier);
    if (reportsAfterTheWait) {
      this.#failAfterTheWait(sessionIdentifier);
    } else {
      this.#report(sessionIdentifier);
    }
  }

  #withoutAFailureThatWaits(sessionIdentifier: string, session: TrackedSession): TrackedSession {
    if (!this.#failuresThatWait.has(sessionIdentifier)) {
      return session;
    }
    this.#stopWaitingToFail(sessionIdentifier);
    return { ...session, status: session.reportedStatus };
  }

  #report(sessionIdentifier: string): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session !== undefined && session.status !== session.reportedStatus) {
      this.#sessions.set(sessionIdentifier, { ...session, reportedStatus: session.status });
      this.#host.updateSession(sessionIdentifier, session.status);
    }
  }

  #failAfterTheWait(sessionIdentifier: string): void {
    const stopWaiting = this.#runAfter(this.#millisecondsAFailureWaits, () => {
      this.#failuresThatWait.delete(sessionIdentifier);
      this.#report(sessionIdentifier);
    });
    this.#failuresThatWait.set(sessionIdentifier, stopWaiting);
  }

  #stopWaitingToFail(sessionIdentifier: string): void {
    this.#failuresThatWait.get(sessionIdentifier)?.();
    this.#failuresThatWait.delete(sessionIdentifier);
  }

  #close(sessionIdentifier: string): void {
    this.#stopWaitingToFail(sessionIdentifier);
    this.#names.forget(sessionIdentifier);
    this.#places.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function raisesARequest(event: HookEvent): boolean {
  return event.name === "PermissionRequest" && event.toolName !== undefined;
}

function statusAfter<Status extends SessionStatus | undefined>(
  event: HookEvent,
  status: Status,
): SessionStatus | Status {
  switch (event.name) {
    case "UserPromptSubmit":
    case "PostToolUse":
    case "SubagentStart":
    case "SubagentStop":
      return "working";
    case "PreToolUse":
      return event.toolName === toolThatAsksTheUser ? "requires_action" : "working";
    case "Stop":
    case "Interrupt":
      return "completed";
    case "PreModelRequest":
      return status !== undefined && isARequestOfTheTurn(event) ? "working" : status;
    case "PostModelRequest":
      return status !== undefined && endsTheTurnOnAFailure(event) ? "failed" : status;
    default:
      return status;
  }
}

function isARequestOfTheTurn(event: HookEvent): boolean {
  return (
    event.subagentIdentifier === undefined && event.modelRequestKind === kindOfARequestOfTheTurn
  );
}

function endsTheTurnOnAFailure(event: HookEvent): boolean {
  return (
    event.subagentIdentifier === undefined &&
    event.modelRequestStatus === "failed" &&
    event.modelRequestKind !== kindThatDoesNotEndATurn
  );
}
