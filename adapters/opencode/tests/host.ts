import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  PlanEntry,
  QuestionOutcome,
  QuestionRequest,
  SessionStarted,
  SessionStatus,
} from "@blossom/adapter";

interface Raised<Request, Outcome> {
  request: Request;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: Outcome) => void;
}

export class RecordingHost implements Host {
  readonly calls: string[] = [];
  readonly work: string[] = [];
  readonly permissions: Raised<PermissionRequest, PermissionOutcome>[] = [];
  readonly questions: Raised<QuestionRequest, QuestionOutcome>[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string): void {
    this.work.push(`${sessionIdentifier} titled ${title}`);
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
    this.calls.push(`requested ${request.sessionId} ${request.toolCall.title}`);
    return new Promise((answer) => {
      withdrawal?.addEventListener("abort", () => answer({ outcome: "cancelled" }), { once: true });
      this.permissions.push({ request, withdrawal, answer });
    });
  }

  askQuestion(request: QuestionRequest, withdrawal?: AbortSignal): Promise<QuestionOutcome> {
    this.calls.push(`asked ${request.sessionId} ${request.question}`);
    return new Promise((answer) => {
      withdrawal?.addEventListener("abort", () => answer({ outcome: "cancelled" }), { once: true });
      this.questions.push({ request, withdrawal, answer });
    });
  }
}
