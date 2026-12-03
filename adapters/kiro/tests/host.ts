import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  PlanEntry,
  QuestionOutcome,
  SessionStarted,
  SessionStatus,
  SessionTerminal,
} from "@blossom/adapter";

interface RaisedRequest {
  request: PermissionRequest;
  sessionWasStarted: boolean;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: PermissionOutcome) => void;
}

export class RecordingHost implements Host {
  readonly places: string[] = [];
  readonly calls: string[] = [];
  readonly work: string[] = [];
  readonly raised: RaisedRequest[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string, branch?: string, project?: string): void {
    this.work.push(`${sessionIdentifier} titled ${title} of ${project}`);
  }

  placeSession(sessionIdentifier: string, terminal: SessionTerminal): void {
    this.places.push(`${sessionIdentifier} in ${terminal.program} ${terminal.device}`);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.work.push(`${sessionIdentifier} does "${activity}"`);
  }

  updateStages(): void {}

  reportSubagents(sessionIdentifier: string, running: number): void {
    this.work.push(`${sessionIdentifier} runs ${running}`);
  }

  reportContext(sessionIdentifier: string, context: string[]): void {
    this.work.push(`${sessionIdentifier} in ${context.join(" ")}`);
  }

  reportPlan(sessionIdentifier: string, entries: PlanEntry[]): void {
    const steps = entries.map((entry) => `${entry.content}:${entry.status}`).join(" ");
    this.work.push(`${sessionIdentifier} plans ${steps}`.trimEnd());
  }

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
        sessionWasStarted: this.calls.includes(`started ${request.sessionId} kiro`),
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

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
