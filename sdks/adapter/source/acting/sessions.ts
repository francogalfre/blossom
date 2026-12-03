import type { Approval, StopReason } from "../protocol/acting.ts";

export interface Sessions {
  newSession?(request: NewSession): Promise<string>;
  prompt?(prompt: Prompt, cancellation: AbortSignal): Promise<StopReason>;
  cancelTurn?(cancellation: TurnCancellation): Promise<void>;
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

export interface TurnCancellation {
  sessionId: string;
  isPromptAborted: boolean;
}
