import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type { SessionStarted, SessionStatus, Stage } from "./protocol/session.ts";

export interface Host {
  startSession(session: SessionStarted): void;
  updateSession(sessionId: string, status: SessionStatus): void;
  updateStages(sessionId: string, stages: Stage[]): void;
  closeSession(sessionId: string): void;
  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome>;
}
