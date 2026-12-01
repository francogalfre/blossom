import type { Host } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { titleOfToolCall } from "../hook/title.ts";
import { decisionAfter, optionsFor } from "../permission/answer.ts";
import { type AskedQuestion, decisionAfterAnswer, optionsOf } from "../question/answer.ts";

interface ToolCall {
  sessionIdentifier: string;
  subagentIdentifier: string | undefined;
  toolName: string;
  toolInput: unknown;
}

interface PendingRequest extends ToolCall {
  withdrawal: AbortController;
}

export class PendingRequests {
  readonly #host: Host;
  readonly #requests = new Set<PendingRequest>();
  readonly #expectedRuns = new Set<ToolCall>();

  constructor(host: Host) {
    this.#host = host;
  }

  requestPermission(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    return this.#hold(event, abandoned, (toolName, withdrawn) =>
      this.#host
        .requestPermission(
          {
            sessionId: event.sessionIdentifier,
            toolCall: {
              toolCallId: crypto.randomUUID(),
              title: titleOfToolCall(toolName, event.toolInput, event.agentType),
            },
            options: optionsFor(event.suggestedRule),
          },
          withdrawn,
        )
        .then((outcome) => decisionAfter(outcome, event.suggestedRule)),
    );
  }

  askQuestion(
    event: HookEvent,
    question: AskedQuestion,
    abandoned: AbortSignal,
  ): Promise<HookDecision | undefined> {
    return this.#hold(event, abandoned, (_, withdrawn) =>
      this.#host
        .askQuestion(
          {
            sessionId: event.sessionIdentifier,
            question: question.question,
            options: optionsOf(question),
          },
          withdrawn,
        )
        .then((outcome) => decisionAfterAnswer(outcome, question)),
    );
  }

  settleBy(event: HookEvent): void {
    if (isTheRunOfATool(event)) {
      this.#settleTheCallThatRan(event);
    } else {
      this.#settleEvery((call) => isLeftBehindBy(event, call));
    }
  }

  settleEverythingOf(sessionIdentifier: string): void {
    this.#settleEvery((call) => call.sessionIdentifier === sessionIdentifier);
  }

  #hold(
    event: HookEvent,
    abandoned: AbortSignal,
    ask: (toolName: string, withdrawn: AbortSignal) => Promise<HookDecision | undefined>,
  ): Promise<HookDecision | undefined> {
    if (event.toolName === undefined) {
      return Promise.resolve(undefined);
    }
    const request: PendingRequest = {
      sessionIdentifier: event.sessionIdentifier,
      subagentIdentifier: event.subagentIdentifier,
      toolName: event.toolName,
      toolInput: event.toolInput,
      withdrawal: new AbortController(),
    };
    const withdrawn = AbortSignal.any([abandoned, request.withdrawal.signal]);
    const answered = ask(request.toolName, withdrawn);
    this.#requests.add(request);
    return Promise.race([answered, noDecisionOnce(withdrawn)])
      .then((decision) => {
        if (allows(decision)) {
          this.#expectedRuns.add({ ...request, toolInput: inputRunBy(decision, request) });
        }
        return decision;
      })
      .finally(() => {
        this.#requests.delete(request);
      });
  }

  #settleTheCallThatRan(toolRun: HookEvent): void {
    const expectedRun = oldestOf(this.#expectedRuns, toolRun);
    if (expectedRun !== undefined) {
      this.#expectedRuns.delete(expectedRun);
      return;
    }
    const request = oldestOf(this.#requests, toolRun);
    if (request !== undefined) {
      this.#withdraw(request);
    }
  }

  #settleEvery(isSettled: (call: ToolCall) => boolean): void {
    for (const expectedRun of this.#expectedRuns) {
      if (isSettled(expectedRun)) {
        this.#expectedRuns.delete(expectedRun);
      }
    }
    for (const request of this.#requests) {
      if (isSettled(request)) {
        this.#withdraw(request);
      }
    }
  }

  #withdraw(request: PendingRequest): void {
    this.#requests.delete(request);
    request.withdrawal.abort();
  }
}

function noDecisionOnce(withdrawn: AbortSignal): Promise<undefined> {
  return new Promise((resolve) => {
    if (withdrawn.aborted) {
      resolve(undefined);
    }
    withdrawn.addEventListener("abort", () => resolve(undefined), { once: true });
  });
}

function inputRunBy(decision: HookDecision | undefined, call: ToolCall): unknown {
  const allowance = decision?.hookSpecificOutput.decision;
  return allowance?.behavior === "allow" && allowance.updatedInput !== undefined
    ? allowance.updatedInput
    : call.toolInput;
}

function allows(decision: HookDecision | undefined): boolean {
  return decision?.hookSpecificOutput.decision.behavior === "allow";
}

function isTheRunOfATool(event: HookEvent): boolean {
  return event.name === "PostToolUse" || event.name === "PostToolUseFailure";
}

function oldestOf<Call extends ToolCall>(calls: Set<Call>, toolRun: HookEvent): Call | undefined {
  return [...calls].find(
    (call) =>
      toolRun.sessionIdentifier === call.sessionIdentifier &&
      toolRun.subagentIdentifier === call.subagentIdentifier &&
      toolRun.toolName === call.toolName &&
      Bun.deepEquals(toolRun.toolInput, call.toolInput),
  );
}

function isLeftBehindBy(event: HookEvent, call: ToolCall): boolean {
  if (event.sessionIdentifier !== call.sessionIdentifier) {
    return false;
  }
  const isOfTheSameThread = event.subagentIdentifier === call.subagentIdentifier;
  switch (event.name) {
    case "PostToolBatch":
      return isOfTheSameThread;
    case "SubagentStop":
      return isOfTheSameThread && call.subagentIdentifier !== undefined;
    case "Stop":
    case "UserPromptSubmit":
      return call.subagentIdentifier === undefined;
    case "StopFailure":
    case "SessionEnd":
      return true;
    default:
      return false;
  }
}
