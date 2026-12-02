export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  folder: string | undefined;
  processIdentifier: number | undefined;
}
