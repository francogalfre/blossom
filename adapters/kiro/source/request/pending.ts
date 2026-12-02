import type { Host } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { titleOfToolCall } from "../hook/title.ts";
import { decisionAfter, options } from "../permission/answer.ts";

interface Answer {
  decision: HookDecision | undefined;
  isSettledByKiro: boolean;
}

interface ToolCall {
  sessionIdentifier: string;
  toolName: string;
  toolInput: unknown;
}

interface PendingRequest extends ToolCall {
  withdrawal: AbortController;
}

const eventsThatLeaveRequestsBehind = new Set(["UserPromptSubmit", "Stop", "SessionEnd"]);

export class PendingRequests {
  readonly #host: Host;
  readonly #requests = new Set<PendingRequest>();
  readonly #expectedRuns = new Set<ToolCall>();

  constructor(host: Host) {
    this.#host = host;
  }

  async requestPermission(
    event: HookEvent,
    toolName: string,
    abandoned: AbortSignal,
  ): Promise<Answer> {
    const request: PendingRequest = {
      sessionIdentifier: event.sessionIdentifier,
      toolName,
      toolInput: event.toolInput,
      withdrawal: new AbortController(),
    };
    const withdrawn = AbortSignal.any([abandoned, request.withdrawal.signal]);
    const answered = this.#host
      .requestPermission(
        {
          sessionId: event.sessionIdentifier,
          toolCall: {
            toolCallId: crypto.randomUUID(),
            title: titleOfToolCall(toolName, event.toolInput),
          },
          options,
        },
        withdrawn,
      )
      .then(decisionAfter);
    this.#requests.add(request);
    try {
      const decision = await Promise.race([answered, noDecisionOnce(withdrawn)]);
      if (decision?.hookSpecificOutput.decision.behavior === "allow") {
        this.#expectedRuns.add(request);
      }
      return { decision, isSettledByKiro: request.withdrawal.signal.aborted };
    } finally {
      this.#requests.delete(request);
    }
  }

  settleBy(event: HookEvent): void {
    if (event.name === "PostToolUse") {
      this.#settleTheCallThatRan(event);
    } else if (eventsThatLeaveRequestsBehind.has(event.name)) {
      this.settleEverythingOf(event.sessionIdentifier);
    }
  }

  settleEverythingOf(sessionIdentifier: string): void {
    for (const expectedRun of this.#expectedRuns) {
      if (expectedRun.sessionIdentifier === sessionIdentifier) {
        this.#expectedRuns.delete(expectedRun);
      }
    }
    for (const request of this.#requests) {
      if (request.sessionIdentifier === sessionIdentifier) {
        this.#withdraw(request);
      }
    }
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

function oldestOf<Call extends ToolCall>(calls: Set<Call>, toolRun: HookEvent): Call | undefined {
  return [...calls].find(
    (call) =>
      toolRun.sessionIdentifier === call.sessionIdentifier &&
      toolRun.toolName === call.toolName &&
      Bun.deepEquals(toolRun.toolInput, call.toolInput),
  );
}
