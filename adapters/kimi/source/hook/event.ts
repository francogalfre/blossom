import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolCallIdentifier: string | undefined;
  toolName: string | undefined;
  toolLabel: string | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
