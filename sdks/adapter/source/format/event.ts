import type { SessionTerminal } from "../protocol/session.ts";
import type { SuggestedRule } from "./rule.ts";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  toolUseIdentifier: string | undefined;
  toolInput: unknown;
  suggestedRule: SuggestedRule | undefined;
  notificationType: string | undefined;
  subagentIdentifier: string | undefined;
  agentType: string | undefined;
  hasRunningSubagent: boolean;
  workingDirectory: string | undefined;
  promptTitle: string | undefined;
  transcriptPath: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
