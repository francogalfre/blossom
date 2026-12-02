import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  QuestionOutcome,
  SessionStarted,
  SessionStatus,
} from "@blossom/adapter";

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly titles: string[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string, branch?: string, project?: string): void {
    this.titles.push(`${sessionIdentifier} ${title} ${branch} ${project}`);
  }

  reportActivity(): void {}

  updateStages(): void {}

  reportSubagents(): void {}

  reportContext(): void {}

  reportPlan(): void {}

  reportOutput(): void {}

  closeSession(sessionIdentifier: string): void {
    this.calls.push(`closed ${sessionIdentifier}`);
  }

  requestPermission(request: PermissionRequest): Promise<PermissionOutcome> {
    this.calls.push(`requested ${request.sessionId}`);
    return Promise.resolve({ outcome: "cancelled" });
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
