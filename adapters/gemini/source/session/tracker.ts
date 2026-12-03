import { type Host, SessionNames, SessionPlaces, type SessionStatus } from "@blossom/adapter";
import type { HookEvent } from "../hook/event.ts";

interface TrackedSession {
  status: SessionStatus;
  processIdentifier: number | undefined;
}

const statusOfAStartedSession: SessionStatus = "working";

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #sessions = new Map<string, TrackedSession>();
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
    if (event.name === "SessionEnd") {
      this.#close(event.sessionIdentifier);
      return;
    }
    const session = this.#sessions.get(event.sessionIdentifier);
    const status = statusAfter(event, session?.status);
    if (status === undefined) {
      return;
    }
    if (session === undefined) {
      this.#host.startSession({
        sessionId: event.sessionIdentifier,
        agentId: this.#agentIdentifier,
      });
    }
    this.#names.observe(event.sessionIdentifier, { folder: event.folder });
    this.#places.place(event.sessionIdentifier, event.terminal);
    this.#sessions.set(event.sessionIdentifier, {
      status,
      processIdentifier: event.processIdentifier ?? session?.processIdentifier,
    });
    if (status !== (session?.status ?? statusOfAStartedSession)) {
      this.#host.updateSession(event.sessionIdentifier, status);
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

  #close(sessionIdentifier: string): void {
    this.#names.forget(sessionIdentifier);
    this.#places.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function statusAfter(
  event: HookEvent,
  status: SessionStatus | undefined,
): SessionStatus | undefined {
  switch (event.name) {
    case "BeforeAgent":
    case "AfterTool":
      return "working";
    case "BeforeTool":
      return status === "requires_action" ? status : "working";
    case "AfterAgent":
      return "completed";
    case "Notification":
      return "requires_action";
    default:
      return status;
  }
}
