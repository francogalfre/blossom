export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  status: string | undefined;
  folder: string | undefined;
  processIdentifier: number | undefined;
}
