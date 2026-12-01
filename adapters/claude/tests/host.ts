import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  SessionStarted,
  SessionStatus,
  Stage,
} from "@blossom/adapter";

interface RaisedRequest {
  request: PermissionRequest;
  sessionWasStarted: boolean;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: PermissionOutcome) => void;
}

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly titles: string[] = [];
  readonly journal: string[] = [];
  readonly raised: RaisedRequest[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
    this.journal.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title: string): void {
    this.titles.push(`${sessionIdentifier} ${title}`);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.journal.push(`${sessionIdentifier} does "${activity}"`);
  }

  updateStages(sessionIdentifier: string, stages: Stage[]): void {
    this.calls.push(`stages ${sessionIdentifier} ${stages.map((stage) => stage.status).join(" ")}`);
  }

  reportSubagents(): void {}

  reportContext(): void {}

  reportPlan(): void {}

  reportOutput(): void {}

  closeSession(sessionIdentifier: string): void {
    this.calls.push(`closed ${sessionIdentifier}`);
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    return new Promise((answer) => {
      this.raised.push({
        request,
        sessionWasStarted: this.calls.includes(`started ${request.sessionId} claude`),
        withdrawal,
        answer,
      });
    });
  }

  answer(position: number, outcome: PermissionOutcome): void {
    this.raised[position]?.answer(outcome);
  }

  withdrawn(): boolean[] {
    return this.raised.map((raised) => raised.withdrawal?.aborted === true);
  }
}
