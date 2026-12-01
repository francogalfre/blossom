export interface SessionStarted {
  sessionId: string;
  agentId: string;
  url?: string;
}

export interface SessionProgress {
  completed: number;
  total: number;
}

export type SessionStatus = "working" | "requires_action" | "completed" | "failed";

export interface Stage {
  name: string;
  status: StageStatus;
}

export type StageStatus = "pending" | "in_progress" | "completed" | "failed" | "skipped";
