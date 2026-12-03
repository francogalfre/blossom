export interface HookEvent {
  sessionIdentifier: string;
  name: string;
  toolCallIdentifier: string | undefined;
  toolName: string | undefined;
  toolLabel: string | undefined;
  hasToolFailed: boolean;
  promptTitle: string | undefined;
  inputKind: string | undefined;
  hasTurnFailed: boolean;
  childSession: string | undefined;
  processIdentifier: number | undefined;
}
