import type { Host } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { titleOfToolCall } from "../hook/title.ts";
import { decisionAfter, optionsFor } from "./answer.ts";

interface ToolCall {
  sessionIdentifier: string;
  subagentIdentifier: string | undefined;
  toolName: string;
  toolInput: unknown;
}

interface PendingPermission extends ToolCall {
  withdrawal: AbortController;
}

export class PendingPermissions {
  readonly #host: Host;
  readonly #permissions = new Set<PendingPermission>();
  readonly #expectedRuns = new Set<ToolCall>();

  constructor(host: Host) {
    this.#host = host;
  }

  request(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    if (event.toolName === undefined) {
      return Promise.resolve(undefined);
    }
    const permission: PendingPermission = {
      sessionIdentifier: event.sessionIdentifier,
      subagentIdentifier: event.subagentIdentifier,
      toolName: event.toolName,
      toolInput: event.toolInput,
      withdrawal: new AbortController(),
    };
    const withdrawn = AbortSignal.any([abandoned, permission.withdrawal.signal]);
    const answered = this.#host
      .requestPermission(
        {
          sessionId: event.sessionIdentifier,
          toolCall: {
            toolCallId: crypto.randomUUID(),
            title: titleOfToolCall(event.toolName, event.toolInput, event.agentType),
          },
          options: optionsFor(event.suggestedRule),
        },
        withdrawn,
      )
      .then((outcome) => decisionAfter(outcome, event.suggestedRule));
    this.#permissions.add(permission);
    return Promise.race([answered, noDecisionOnce(withdrawn)])
      .then((decision) => {
        if (allows(decision)) {
          this.#expectedRuns.add(permission);
        }
        return decision;
      })
      .finally(() => {
        this.#permissions.delete(permission);
      });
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

  #settleTheCallThatRan(toolRun: HookEvent): void {
    const expectedRun = oldestOf(this.#expectedRuns, toolRun);
    if (expectedRun !== undefined) {
      this.#expectedRuns.delete(expectedRun);
      return;
    }
    const permission = oldestOf(this.#permissions, toolRun);
    if (permission !== undefined) {
      this.#withdraw(permission);
    }
  }

  #settleEvery(isSettled: (call: ToolCall) => boolean): void {
    for (const expectedRun of this.#expectedRuns) {
      if (isSettled(expectedRun)) {
        this.#expectedRuns.delete(expectedRun);
      }
    }
    for (const permission of this.#permissions) {
      if (isSettled(permission)) {
        this.#withdraw(permission);
      }
    }
  }

  #withdraw(permission: PendingPermission): void {
    this.#permissions.delete(permission);
    permission.withdrawal.abort();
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
