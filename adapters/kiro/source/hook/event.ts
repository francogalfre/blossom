import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  toolInput: unknown;
  toolLabel: string | undefined;
  hasToolFailed: boolean;
  folder: string | undefined;
  promptTitle: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
