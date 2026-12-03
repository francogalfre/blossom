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
  readonly work: string[] = [];
  readonly places: string[] = [];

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

  requestPermission(request: PermissionRequest): Promise<PermissionOutcome> {
    this.calls.push(`requested ${request.sessionId}`);
    return Promise.resolve({ outcome: "cancelled" });
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}
