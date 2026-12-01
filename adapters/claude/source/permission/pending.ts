import type { Host } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { titleOfToolCall } from "../hook/title.ts";
import { decisionAfter, optionsFor } from "./answer.ts";

interface PendingPermission {
  sessionIdentifier: string;
  subagentIdentifier: string | undefined;
  toolName: string;
  toolInput: unknown;
  withdrawal: AbortController;
}

export class PendingPermissions {
  readonly #host: Host;
  readonly #permissions = new Set<PendingPermission>();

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
    return Promise.race([answered, noDecisionOnce(withdrawn)]).finally(() => {
      this.#permissions.delete(permission);
    });
  }

  withdrawSettledBy(event: HookEvent): void {
    for (const permission of this.#permissions) {
      if (isSettledBy(event, permission)) {
        permission.withdrawal.abort();
      }
    }
  }

  withdrawEveryRequestOf(sessionIdentifier: string): void {
    for (const permission of this.#permissions) {
      if (permission.sessionIdentifier === sessionIdentifier) {
        permission.withdrawal.abort();
      }
    }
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

function isSettledBy(event: HookEvent, permission: PendingPermission): boolean {
  if (event.sessionIdentifier !== permission.sessionIdentifier) {
    return false;
  }
  const isOfTheSameThread = event.subagentIdentifier === permission.subagentIdentifier;
  switch (event.name) {
    case "PostToolUse":
    case "PostToolUseFailure":
      return (
        isOfTheSameThread &&
        event.toolName === permission.toolName &&
        Bun.deepEquals(event.toolInput, permission.toolInput)
      );
    case "PostToolBatch":
      return isOfTheSameThread;
    case "SubagentStop":
      return isOfTheSameThread && permission.subagentIdentifier !== undefined;
    case "Stop":
    case "UserPromptSubmit":
      return permission.subagentIdentifier === undefined;
    case "StopFailure":
    case "SessionEnd":
      return true;
    default:
      return false;
  }
}
