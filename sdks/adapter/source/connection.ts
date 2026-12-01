import type { Host } from "./host.ts";
import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type { SessionProgress, SessionStarted, SessionStatus, Stage } from "./protocol/session.ts";
import type { StdioTransport } from "./transport/stdio.ts";

export class Connection implements Host {
  readonly #transport: StdioTransport;
  readonly #pendingPermissions = new Map<number, (outcome: PermissionOutcome) => void>();
  #nextRequestIdentifier = 1;

  constructor(transport: StdioTransport) {
    this.#transport = transport;
  }

  startSession(session: SessionStarted): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/started",
      params: session,
    });
  }

  updateSession(sessionId: string, status: SessionStatus, reason?: string): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update: { sessionUpdate: "status_update", status, reason } },
    });
  }

  nameSession(sessionId: string, title: string, branch?: string): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update: { sessionUpdate: "session_info_update", title, branch } },
    });
  }

  reportActivity(sessionId: string, activity: string, progress?: SessionProgress): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update: { sessionUpdate: "activity_update", activity, progress } },
    });
  }

  updateStages(sessionId: string, stages: Stage[]): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update: { sessionUpdate: "stages_update", stages } },
    });
  }

  closeSession(sessionId: string): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/closed",
      params: { sessionId },
    });
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    const identifier = this.#nextRequestIdentifier++;
    this.#transport.send({
      jsonrpc: "2.0",
      id: identifier,
      method: "session/request_permission",
      params: request,
    });
    const withdraw = (): void => {
      this.#transport.send({
        jsonrpc: "2.0",
        method: "$/cancel_request",
        params: { requestId: identifier },
      });
    };
    if (withdrawal?.aborted) {
      withdraw();
    } else {
      withdrawal?.addEventListener("abort", withdraw, { once: true });
    }
    return new Promise((resolve) => {
      this.#pendingPermissions.set(identifier, (outcome) => {
        withdrawal?.removeEventListener("abort", withdraw);
        resolve(outcome);
      });
    });
  }

  resolve(identifier: number, result: unknown): void {
    const resolve = this.#pendingPermissions.get(identifier);
    this.#pendingPermissions.delete(identifier);
    resolve?.((result as { outcome: PermissionOutcome }).outcome);
  }
}
