import type { Host } from "./host.ts";
import type { PermissionOutcome, PermissionRequest } from "./protocol/permission.ts";
import type {
  AskedQuestion,
  Elicitation,
  ElicitationProperty,
  ElicitationResult,
  QuestionAnswer,
  QuestionOutcome,
  QuestionRequest,
  QuestionsOutcome,
  QuestionsRequest,
} from "./protocol/question.ts";
import type {
  PlanEntry,
  SessionChange,
  SessionProgress,
  SessionStarted,
  SessionStatus,
  SessionTerminal,
  Stage,
} from "./protocol/session.ts";
import { OutputPacer } from "./session/pacer.ts";
import { type Clock, systemClock } from "./system/clock.ts";
import { contentWithinLimits, contextWithinLimits, entriesWithinLimits } from "./text/limits.ts";
import type { StdioTransport } from "./transport/stdio.ts";
import { isRecord } from "./value/record.ts";

const answerProperty = "answer";

export class Connection implements Host {
  readonly #transport: StdioTransport;
  readonly #pendingRequests = new Map<number, (result: unknown) => void>();
  readonly #outputs: OutputPacer;
  readonly #sentPlans = new Map<string, string>();
  #nextRequestIdentifier = 1;

  constructor(transport: StdioTransport, clock: Clock = systemClock) {
    this.#transport = transport;
    this.#outputs = new OutputPacer(clock, (sessionId, text) => {
      this.#update(sessionId, { sessionUpdate: "output_update", text });
    });
  }

  startSession(session: SessionStarted): void {
    this.#forget(session.sessionId);
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/started",
      params: session,
    });
  }

  updateSession(sessionId: string, status: SessionStatus, reason?: string): void {
    this.#outputs.flush(sessionId);
    this.#sentPlans.delete(sessionId);
    this.#update(sessionId, { sessionUpdate: "status_update", status, reason });
  }

  nameSession(sessionId: string, title?: string, branch?: string, project?: string): void {
    this.#update(sessionId, { sessionUpdate: "session_info_update", title, branch, project });
  }

  placeSession(sessionId: string, terminal: SessionTerminal): void {
    this.#update(sessionId, { sessionUpdate: "session_info_update", terminal });
  }

  reportActivity(sessionId: string, activity: string, progress?: SessionProgress): void {
    this.#update(sessionId, { sessionUpdate: "activity_update", activity, progress });
  }

  updateStages(sessionId: string, stages: Stage[]): void {
    this.#update(sessionId, { sessionUpdate: "stages_update", stages });
  }

  reportSubagents(sessionId: string, running: number): void {
    this.#update(sessionId, { sessionUpdate: "subagents_update", running });
  }

  reportContext(sessionId: string, context: string[]): void {
    this.#update(sessionId, {
      sessionUpdate: "context_update",
      context: contextWithinLimits(context),
    });
  }

  reportPlan(sessionId: string, entries: PlanEntry[]): void {
    const kept = entriesWithinLimits(entries);
    const plan = JSON.stringify(kept);
    if (this.#sentPlans.get(sessionId) === plan) {
      return;
    }
    this.#sentPlans.set(sessionId, plan);
    this.#update(sessionId, { sessionUpdate: "plan", entries: kept });
  }

  reportOutput(sessionId: string, text: string): void {
    this.#outputs.report(sessionId, text);
  }

  closeSession(sessionId: string): void {
    this.#forget(sessionId);
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/closed",
      params: { sessionId },
    });
  }

  requestPermission(
    request: PermissionRequest,
    withdrawal?: AbortSignal,
  ): Promise<PermissionOutcome> {
    const content = request.toolCall.content;
    const toolCall =
      content === undefined
        ? request.toolCall
        : { ...request.toolCall, content: contentWithinLimits(content) };
    return this.#request("session/request_permission", { ...request, toolCall }, withdrawal).then(
      (result) => (result as { outcome: PermissionOutcome }).outcome,
    );
  }

  askQuestion(request: QuestionRequest, withdrawal?: AbortSignal): Promise<QuestionOutcome> {
    const elicitation: Elicitation = {
      sessionId: request.sessionId,
      mode: "form",
      message: request.question,
      requestedSchema: {
        type: "object",
        properties: {
          [answerProperty]: {
            type: "string",
            oneOf: request.options.map((option) => ({
              const: option.optionId,
              title: option.name,
            })),
          },
        },
        required: [answerProperty],
      },
    };
    return this.#request("elicitation/create", elicitation, withdrawal).then((result) =>
      outcomeOf(result as ElicitationResult),
    );
  }

  askQuestions(request: QuestionsRequest, withdrawal?: AbortSignal): Promise<QuestionsOutcome> {
    const { questions } = request;
    const names =
      questions.length === 1
        ? [answerProperty]
        : questions.map((_, index) => `${answerProperty}${index + 1}`);
    const elicitation: Elicitation = {
      sessionId: request.sessionId,
      mode: "form",
      message: questions.length === 1 ? (questions[0]?.question ?? "") : request.message,
      requestedSchema: {
        type: "object",
        properties: Object.fromEntries(
          questions.map((asked, index) => [names[index], propertyOf(asked)]),
        ),
        required: names,
      },
    };
    return this.#request("elicitation/create", elicitation, withdrawal).then((result) =>
      answersOf(result as ElicitationResult, names, questions),
    );
  }

  resolve(identifier: number, result: unknown): void {
    const resolve = this.#pendingRequests.get(identifier);
    this.#pendingRequests.delete(identifier);
    resolve?.(result);
  }

  #request(method: string, params: unknown, withdrawal?: AbortSignal): Promise<unknown> {
    const identifier = this.#nextRequestIdentifier++;
    this.#transport.send({ jsonrpc: "2.0", id: identifier, method, params });
    const withdraw = (): void => {
      this.#transport.send({
        jsonrpc: "2.0",
        method: "$/cancel_request",
        params: { requestId: identifier },
      });
    };
    if (withdrawal?.aborted) {
      withdraw();
    } else {
      withdrawal?.addEventListener("abort", withdraw, { once: true });
    }
    return new Promise((resolve) => {
      this.#pendingRequests.set(identifier, (result) => {
        withdrawal?.removeEventListener("abort", withdraw);
        resolve(result);
      });
    });
  }

  #update(sessionId: string, update: SessionChange): void {
    this.#transport.send({
      jsonrpc: "2.0",
      method: "session/update",
      params: { sessionId, update },
    });
  }

  #forget(sessionId: string): void {
    this.#outputs.forget(sessionId);
    this.#sentPlans.delete(sessionId);
  }
}

function outcomeOf(result: ElicitationResult): QuestionOutcome {
  const answer = isRecord(result) && result.action === "accept" ? result.content : undefined;
  const optionId = isRecord(answer) ? answer[answerProperty] : undefined;
  return typeof optionId === "string"
    ? { outcome: "selected", optionId }
    : { outcome: "cancelled" };
}

function propertyOf(asked: AskedQuestion): ElicitationProperty {
  const property: ElicitationProperty = { type: "string", title: asked.question };
  if (asked.options.length > 0) {
    property.oneOf = asked.options.map((option) => ({
      const: option.optionId,
      title: option.name,
    }));
    if (asked.takesText) {
      property.takesText = true;
    }
  }
  return property;
}

function answersOf(
  result: ElicitationResult,
  names: string[],
  questions: AskedQuestion[],
): QuestionsOutcome {
  const content = isRecord(result) && result.action === "accept" ? result.content : undefined;
  const answers = questions.map((asked, index): QuestionAnswer | undefined => {
    const value = isRecord(content) ? content[names[index] ?? ""] : undefined;
    if (typeof value !== "string") {
      return undefined;
    }
    if (asked.options.some((option) => option.optionId === value)) {
      return { optionId: value };
    }
    return asked.takesText || asked.options.length === 0 ? { text: value } : undefined;
  });
  return answers.every((answer) => answer !== undefined)
    ? { outcome: "answered", answers }
    : { outcome: "cancelled" };
}
