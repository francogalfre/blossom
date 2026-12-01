export interface SessionStarted {
  sessionId: string;
  agentId: string;
  url?: string;
}

export type SessionStatus = "working" | "requires_action" | "completed" | "failed";

export interface Stage {
  name: string;
  status: StageStatus;
}

export type StageStatus = "pending" | "in_progress" | "completed" | "failed" | "skipped";
