import type {
  Host,
  PermissionOutcome,
  PermissionRequest,
  PlanEntry,
  QuestionOutcome,
  QuestionsOutcome,
  QuestionsRequest,
  SessionStarted,
  SessionStatus,
  SessionTerminal,
  Stage,
} from "@blossom/adapter";

interface RaisedQuestion {
  question: QuestionsRequest;
  sessionWasStarted: boolean;
  withdrawal: AbortSignal | undefined;
  answer: (outcome: QuestionsOutcome) => void;
}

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
  readonly work: string[] = [];
  readonly raised: RaisedRequest[] = [];
  readonly asked: RaisedQuestion[] = [];
  readonly places: string[] = [];

  startSession(session: SessionStarted): void {
    this.calls.push(`started ${session.sessionId} ${session.agentId}`);
  }

  updateSession(sessionIdentifier: string, status: SessionStatus): void {
    this.calls.push(`${status} ${sessionIdentifier}`);
    this.journal.push(`${status} ${sessionIdentifier}`);
  }

  nameSession(sessionIdentifier: string, title?: string, branch?: string, project?: string): void {
    this.titles.push(`${sessionIdentifier} ${title} ${branch} ${project}`);
  }

  placeSession(sessionIdentifier: string, terminal: SessionTerminal): void {
    this.places.push(`${sessionIdentifier} in ${terminal.program} ${terminal.device}`);
  }

  reportActivity(sessionIdentifier: string, activity: string): void {
    this.journal.push(`${sessionIdentifier} does "${activity}"`);
  }

  updateStages(sessionIdentifier: string, stages: Stage[]): void {
    this.calls.push(`stages ${sessionIdentifier} ${stages.map((stage) => stage.status).join(" ")}`);
  }

  reportSubagents(sessionIdentifier: string, running: number): void {
    this.work.push(`${sessionIdentifier} runs ${running}`);
  }

  reportContext(sessionIdentifier: string, context: string[]): void {
    this.work.push(`${sessionIdentifier} in ${context.join(" ")}`);
  }

  reportPlan(sessionIdentifier: string, entries: PlanEntry[]): void {
    const steps = entries.map((entry) => `${entry.content}:${entry.status}`);
    this.work.push(`${sessionIdentifier} plans ${steps.join(" ")}`);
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

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }

  askQuestions(question: QuestionsRequest, withdrawal?: AbortSignal): Promise<QuestionsOutcome> {
    return new Promise((answer) => {
      this.asked.push({
        question,
        sessionWasStarted: this.calls.includes(`started ${question.sessionId} claude`),
        withdrawal,
        answer,
      });
    });
  }
}
