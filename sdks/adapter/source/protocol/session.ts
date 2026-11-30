export interface SessionStarted {
  sessionId: string;
  agentId: string;
}

export type SessionStatus = "working" | "completed" | "failed";
