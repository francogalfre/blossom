import type { SessionTerminal } from "@blossom/adapter";

export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  folder: string | undefined;
  processIdentifier: number | undefined;
  terminal: SessionTerminal | undefined;
}
