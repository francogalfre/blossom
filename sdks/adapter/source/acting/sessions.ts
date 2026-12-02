import type { Approval, StopReason } from "../protocol/acting.ts";

export interface Sessions {
  newSession?(request: NewSession): Promise<string>;
  prompt?(prompt: Prompt, cancellation: AbortSignal): Promise<StopReason>;
  closeSession?(sessionId: string): Promise<void>;
}

export interface NewSession {
  agentId: string;
  cwd: string;
  approval: Approval;
}

export interface Prompt {
  sessionId: string;
  text: string;
}
