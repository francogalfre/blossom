import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  toolCallIdentifier: string | undefined;
  toolLabel: string | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  hasFailed: boolean;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
