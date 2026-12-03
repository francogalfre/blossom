import type { SessionTerminal } from "../protocol/session.ts";

export interface ExtensionEvent {
  name: string;
  sessionIdentifier: string;
  processIdentifier: number | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  callIdentifier: string | undefined;
  toolName: string | undefined;
  path: string | undefined;
  failed: boolean;
  continues: boolean;
  reason: string | undefined;
  reviewIdentifier: string | undefined;
  plan: string | undefined;
  terminal: SessionTerminal | undefined;
}
