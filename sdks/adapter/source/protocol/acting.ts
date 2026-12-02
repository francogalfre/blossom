export interface AgentCapabilities {
  start?: boolean;
  prompt?: boolean;
  cancel?: boolean;
}

export type Approval = "ask_before_commands" | "ask_before_edits";

export type StopReason = "end_turn" | "max_tokens" | "max_turn_requests" | "refusal" | "cancelled";

export interface NewSessionRequest {
  agentId: string;
  cwd: string;
  approval: Approval;
}

export interface PromptRequest {
  sessionId: string;
  prompt: { type: "text"; text: string }[];
}

export interface SessionTarget {
  sessionId: string;
}
