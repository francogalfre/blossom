import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolCallIdentifier: string | undefined;
  toolName: string | undefined;
  toolLabel: string | undefined;
  hasToolFailed: boolean;
  folder: string | undefined;
  promptTitle: string | undefined;
  waitReason: string | undefined;
  turnStatus: string | undefined;
  subagentIdentifier: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
