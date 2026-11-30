export interface SessionStarted {
  sessionId: string;
  agentId: string;
}

export type SessionStatus = "working" | "requires_action" | "completed" | "failed";
