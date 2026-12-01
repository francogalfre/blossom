export interface SessionStarted {
  sessionId: string;
  agentId: string;
}

export interface SessionProgress {
  completed: number;
  total: number;
}

export type SessionStatus = "working" | "requires_action" | "completed" | "failed";
