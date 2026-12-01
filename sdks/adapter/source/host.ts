import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type { SessionProgress, SessionStarted, SessionStatus } from "./protocol/session.ts";

export interface Host {
  startSession(session: SessionStarted): void;
  updateSession(sessionId: string, status: SessionStatus, reason?: string): void;
  nameSession(sessionId: string, title: string): void;
  reportActivity(sessionId: string, activity: string, progress?: SessionProgress): void;
  closeSession(sessionId: string): void;
  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome>;
}
