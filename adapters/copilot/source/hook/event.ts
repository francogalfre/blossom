export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  toolLabel: string | undefined;
  folder: string | undefined;
  promptTitle: string | undefined;
  notificationType: string | undefined;
  isInsideASubagent: boolean;
  isRecoverable: boolean | undefined;
  processIdentifier: number | undefined;
}
