import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  status: string | undefined;
  folder: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
