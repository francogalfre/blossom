import type { Host } from "./host.ts";
import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type {
  PlanEntry,
  SessionChange,
  SessionProgress,
  SessionStarted,
  SessionStatus,
  Stage,
} from "./protocol/session.ts";
import { OutputPacer } from "./session/pacer.ts";
import { type Clock, systemClock } from "./system/clock.ts";
import { contextWithinLimits, entriesWithinLimits } from "./text/limits.ts";
import type { StdioTransport } from "./transport/stdio.ts";

export class Connection implements Host {
  readonly #transport: StdioTransport;
  readonly #pendingPermissions = new Map<number, (outcome: PermissionOutcome) => void>();
  readonly #outputs: OutputPacer;
  readonly #sentPlans = new Map<string, string>();
  #nextRequestIdentifier = 1;

  constructor(transport: StdioTransport, clock: Clock = systemClock) {
    this.#transport = transport;
    this.#outputs = new OutputPacer(clock, (sessionId, text) => {
      this.#update(sessionId, { sessionUpdate: "output_update", text });
    });
  }

  startSession(session: SessionStarted): void {
    this.#forget(session.sessionId);
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/started",
      params: session,
    });
  }

  updateSession(sessionId: string, status: SessionStatus, reason?: string): void {
    this.#outputs.flush(sessionId);
    this.#sentPlans.delete(sessionId);
    this.#update(sessionId, { sessionUpdate: "status_update", status, reason });
  }

  nameSession(sessionId: string, title: string, branch?: string): void {
    this.#update(sessionId, { sessionUpdate: "session_info_update", title, branch });
  }

  reportActivity(sessionId: string, activity: string, progress?: SessionProgress): void {
    this.#update(sessionId, { sessionUpdate: "activity_update", activity, progress });
  }

  updateStages(sessionId: string, stages: Stage[]): void {
    this.#update(sessionId, { sessionUpdate: "stages_update", stages });
  }

  reportSubagents(sessionId: string, running: number): void {
    this.#update(sessionId, { sessionUpdate: "subagents_update", running });
  }

  reportContext(sessionId: string, context: string[]): void {
    this.#update(sessionId, {
      sessionUpdate: "context_update",
      context: contextWithinLimits(context),
    });
  }

  reportPlan(sessionId: string, entries: PlanEntry[]): void {
    const kept = entriesWithinLimits(entries);
    const plan = JSON.stringify(kept);
    if (this.#sentPlans.get(sessionId) === plan) {
      return;
    }
    this.#sentPlans.set(sessionId, plan);
    this.#update(sessionId, { sessionUpdate: "plan", entries: kept });
  }

  reportOutput(sessionId: string, text: string): void {
    this.#outputs.report(sessionId, text);
  }

  closeSession(sessionId: string): void {
    this.#forget(sessionId);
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

  #update(sessionId: string, update: SessionChange): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update },
    });
  }

  #forget(sessionId: string): void {
    this.#outputs.forget(sessionId);
    this.#sentPlans.delete(sessionId);
  }
}
