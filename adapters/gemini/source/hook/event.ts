export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  notificationType: string | undefined;
  processIdentifier: number | undefined;
}
