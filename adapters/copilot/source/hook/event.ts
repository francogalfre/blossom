export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  folder: string | undefined;
  notificationType: string | undefined;
  isInsideASubagent: boolean;
  isRecoverable: boolean | undefined;
  processIdentifier: number | undefined;
}
