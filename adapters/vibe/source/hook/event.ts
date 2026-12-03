import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  parentIdentifier: string | undefined;
  name: string;
  toolCallIdentifier: string | undefined;
  toolName: string | undefined;
  toolLabel: string | undefined;
  hasToolFailed: boolean;
  folder: string | undefined;
  promptTitle: string | undefined;
  notificationType: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
