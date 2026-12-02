import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  QuestionOutcome,
  SessionStarted,
  SessionStatus,
  Stage,
} from "@blossom/adapter";

interface RaisedRequest {
  request: PermissionRequest;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: PermissionOutcome) => void;
}

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly raised: RaisedRequest[] = [];
  readonly names: string[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId} ${session.url ?? ""}`);
  }

  updateSession(sessionId: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionId}`);
  }

  nameSession(sessionId: string, title: string, branch?: string, project?: string): void {
    this.names.push(`${sessionId} ${title} ${branch ?? ""} ${project ?? ""}`);
  }

  reportActivity(): void {}

  updateStages(sessionId: string, stages: Stage[]): void {
    this.calls.push(`stages ${sessionId} ${stages.map((stage) => stage.status).join(" ")}`);
  }

  reportSubagents(): void {}

  reportContext(): void {}

  reportPlan(): void {}

  reportOutput(): void {}

  closeSession(sessionId: string): void {
    this.calls.push(`closed ${sessionId}`);
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    this.calls.push(`asked ${request.sessionId} ${request.toolCall.title}`);
    return new Promise((answer) => {
      this.raised.push({ request, withdrawal, answer });
    });
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
