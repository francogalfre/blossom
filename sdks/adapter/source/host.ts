import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type { SessionStarted, SessionStatus } from "./protocol/session.ts";

export interface Host {
  startSession(session: SessionStarted): void;
  updateSession(sessionId: string, status: SessionStatus): void;
  requestPermission(request: PermissionRequest): Promise<PermissionOutcome>;
}
