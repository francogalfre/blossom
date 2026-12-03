import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  promptIdentifier: string | undefined;
  toolUseIdentifier: string | undefined;
  toolName: string | undefined;
  toolLabel: string | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  notificationType: string | undefined;
  subagentIdentifier: string | undefined;
  isInsideASubagent: boolean;
  reason: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
