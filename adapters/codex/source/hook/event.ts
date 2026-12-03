import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  toolInput: unknown;
  subagentIdentifier: string | undefined;
  agentType: string | undefined;
  modelRequestKind: string | undefined;
  modelRequestStatus: string | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  processIdentifier: number | undefined;
  transcriptPath: string | undefined;
  terminal: SessionTerminal | undefined;
}
