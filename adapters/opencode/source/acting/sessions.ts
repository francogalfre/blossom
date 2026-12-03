import {
  type Handlers,
  type NewSession,
  type Prompt,
  SessionRefusal,
  type StopReason,
  type TurnCancellation,
} from "@blossom/adapter";
import type { ServiceClient } from "../service/client.ts";
import type { ServiceEvent } from "../service/event.ts";
import type { SessionTracker } from "../session/tracker.ts";
import { rulesOfApproval } from "./rules.ts";

export interface Connection {
  client: ServiceClient;
  tracker: SessionTracker;
}

interface Turn {
  end: (stopReason: StopReason) => void;
  fail: (error: Error) => void;
}

const statusOfAnUnknownSession = 404;

export class OpencodeSessions implements Handlers {
  readonly #turns = new Map<string, Turn>();
  readonly #started = new Set<string>();
  #connection: Connection | undefined;

  connect(connection: Connection): void {
    this.#connection = connection;
  }

  disconnect(): void {
    this.#connection = undefined;
    this.#started.clear();
    for (const turn of this.#turns.values()) {
      turn.fail(new Error("The stream of OpenCode's service ended during the turn"));
    }
    this.#turns.clear();
  }

  observe(event: ServiceEvent): void {
    switch (event.kind) {
      case "succeeded":
      case "failed":
        this.#end(event.sessionIdentifier, "end_turn");
        return;
      case "interrupted":
        this.#end(event.sessionIdentifier, "cancelled");
        return;
      case "deleted":
        this.#started.delete(event.sessionIdentifier);
        this.#end(event.sessionIdentifier, "cancelled");
        return;
      default:
        return;
    }
  }

  async newSession(request: NewSession): Promise<string> {
    const connection = this.#connected();
    const rulesOfTheAgent = await connection.client.rulesOfTheDefaultAgent(request.cwd);
    if (rulesOfTheAgent === undefined) {
      throw new Error("OpenCode's service did not give the rules of its default agent");
    }
    const sessionIdentifier = await connection.client.createSession(
      request.cwd,
      rulesOfApproval(request.approval, rulesOfTheAgent),
    );
    if (sessionIdentifier === undefined) {
      throw new Error("OpenCode's service did not create the session");
    }
    if (this.#connection !== connection) {
      throw new Error("The stream of OpenCode's service ended while the session was created");
    }
    connection.tracker.adopt(sessionIdentifier, request.cwd);
    this.#started.add(sessionIdentifier);
    return sessionIdentifier;
  }

  async prompt(prompt: Prompt, cancellation: AbortSignal): Promise<StopReason> {
    const { sessionId } = prompt;
    const connection = this.#connected();
    if (!connection.tracker.isTracking(sessionId)) {
      throw new SessionRefusal("unknown", "OpenCode reports no such session");
    }
    if (this.#turns.has(sessionId)) {
      throw new Error("A prompt of Blossom is already waiting in this session");
    }
    const ended = Promise.withResolvers<StopReason>();
    this.#turns.set(sessionId, { end: ended.resolve, fail: ended.reject });
    ended.promise.catch(() => undefined);
    const status = await connection.client.prompt(sessionId, prompt.text);
    if (!isSuccess(status)) {
      this.#turns.delete(sessionId);
      if (status === statusOfAnUnknownSession) {
        throw new SessionRefusal("unknown", "OpenCode reports no such session");
      }
      throw new Error(`OpenCode's service answered ${status} to a prompt`);
    }
    return this.#endOf(sessionId, ended.promise, cancellation, connection.client);
  }

  async cancelTurn(cancellation: TurnCancellation): Promise<void> {
    const { sessionId, isPromptAborted } = cancellation;
    if (isPromptAborted) {
      return;
    }
    const connection = this.#connected();
    if (!connection.tracker.isTracking(sessionId)) {
      throw new SessionRefusal("unknown", "OpenCode reports no such session");
    }
    const status = await connection.client.interrupt(sessionId);
    if (!isSuccess(status)) {
      throw new Error(`OpenCode's service answered ${status} to an interrupt`);
    }
  }

  async closeSession(sessionId: string): Promise<void> {
    const connection = this.#connected();
    if (!this.#started.has(sessionId)) {
      throw new SessionRefusal("unknown", "Blossom did not start this session");
    }
    await connection.client.interrupt(sessionId);
    const status = await connection.client.archive(sessionId);
    if (!isSuccess(status) && status !== statusOfAnUnknownSession) {
      throw new Error(`OpenCode's service answered ${status} to archiving a session`);
    }
    this.#started.delete(sessionId);
    connection.tracker.release(sessionId);
  }

  async stop(): Promise<void> {
    const connection = this.#connection;
    if (connection === undefined) {
      return;
    }
    await Promise.all(
      [...this.#started].map((sessionIdentifier) => connection.client.interrupt(sessionIdentifier)),
    );
  }

  async #endOf(
    sessionId: string,
    ended: Promise<StopReason>,
    cancellation: AbortSignal,
    client: ServiceClient,
  ): Promise<StopReason> {
    const cancelled = Promise.withResolvers<StopReason>();
    const interrupt = (): void => {
      void client.interrupt(sessionId).finally(() => cancelled.resolve("cancelled"));
    };
    if (cancellation.aborted) {
      interrupt();
    } else {
      cancellation.addEventListener("abort", interrupt, { once: true });
    }
    try {
      return await Promise.race([ended, cancelled.promise]);
    } finally {
      cancellation.removeEventListener("abort", interrupt);
      this.#turns.delete(sessionId);
    }
  }

  #end(sessionIdentifier: string, stopReason: StopReason): void {
    this.#turns.get(sessionIdentifier)?.end(stopReason);
    this.#turns.delete(sessionIdentifier);
  }

  #connected(): Connection {
    if (this.#connection === undefined) {
      throw new Error("OpenCode's service is not running");
    }
    return this.#connection;
  }
}

function isSuccess(status: number): boolean {
  return status >= 200 && status < 300;
}
