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

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly places: SessionTerminal[] = [];
  readonly requests: PermissionRequest[] = [];
  answer: (withdrawal: AbortSignal | undefined) => Promise<PermissionOutcome> = () =>
    Promise.resolve({ outcome: "cancelled" });

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string, _branch?: string, project?: string): void {
    this.calls.push(`${sessionIdentifier} titled ${title} of ${project}`);
  }

  placeSession(_sessionIdentifier: string, terminal: SessionTerminal): void {
    this.places.push(terminal);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.calls.push(`${sessionIdentifier} does "${activity}"`);
  }

  updateStages(): void {}

  reportSubagents(): void {}

  reportContext(): void {}

  reportPlan(sessionIdentifier: string, entries: PlanEntry[]): void {
    const steps = entries.map((entry) => `${entry.content}:${entry.status}`).join(", ");
    this.calls.push(`${sessionIdentifier} plans ${steps}`.trimEnd());
  }

  reportOutput(): void {}

  closeSession(sessionIdentifier: string): void {
    this.calls.push(`closed ${sessionIdentifier}`);
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    this.requests.push(request);
    this.calls.push(`requested ${request.sessionId}`);
    return this.answer(withdrawal);
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
