export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolName: string | undefined;
  notificationType: string | undefined;
  subagentIdentifier: string | undefined;
  agentType: string | undefined;
  hasRunningSubagent: boolean;
}
