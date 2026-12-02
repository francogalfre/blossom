import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type {
  QuestionOutcome,
  QuestionRequest,
  QuestionsOutcome,
  QuestionsRequest,
} from "./protocol/question.ts";
import type {
  PlanEntry,
  SessionProgress,
  SessionStarted,
  SessionStatus,
  SessionTerminal,
  Stage,
} from "./protocol/session.ts";

export interface Host {
  startSession(session: SessionStarted): void;
  updateSession(sessionId: string, status: SessionStatus, reason?: string): void;
  nameSession(sessionId: string, title?: string, branch?: string, project?: string): void;
  placeSession?(sessionId: string, terminal: SessionTerminal): void;
  reportActivity(sessionId: string, activity: string, progress?: SessionProgress): void;
  updateStages(sessionId: string, stages: Stage[]): void;
  reportSubagents(sessionId: string, running: number): void;
  reportContext(sessionId: string, context: string[]): void;
  reportPlan(sessionId: string, entries: PlanEntry[]): void;
  reportOutput(sessionId: string, text: string): void;
  closeSession(sessionId: string): void;
  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome>;
  askQuestion(request: QuestionRequest, withdrawal?: AbortSignal): Promise<QuestionOutcome>;
  askQuestions?(request: QuestionsRequest, withdrawal?: AbortSignal): Promise<QuestionsOutcome>;
}
