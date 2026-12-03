import type { Host } from "@blossom/adapter";
import type { HookDecision } from "../hook/decision.ts";
import type { HookEvent } from "../hook/event.ts";
import { titleOfToolCall } from "../hook/title.ts";
import { decisionAfter, options } from "./answer.ts";
import { whatTheCallWouldDo } from "./content.ts";

interface PendingPermission {
  sessionIdentifier: string;
  subagentIdentifier: string | undefined;
  withdrawal: AbortController;
}

export class PendingPermissions {
  readonly #host: Host;
  readonly #permissions = new Set<PendingPermission>();

  constructor(host: Host) {
    this.#host = host;
  }

  request(
    event: HookEvent,
    toolName: string,
    abandoned: AbortSignal,
  ): Promise<HookDecision | undefined> {
    const permission: PendingPermission = {
      sessionIdentifier: event.sessionIdentifier,
      subagentIdentifier: event.subagentIdentifier,
      withdrawal: new AbortController(),
    };
    const withdrawn = AbortSignal.any([abandoned, permission.withdrawal.signal]);
    const answered = this.#host
      .requestPermission(
        {
          sessionId: event.sessionIdentifier,
          toolCall: {
            toolCallId: crypto.randomUUID(),
            title: titleOfToolCall(toolName, event.toolInput, event.agentType),
            ...whatTheCallWouldDo(toolName, event.toolInput),
          },
          options,
        },
        withdrawn,
      )
      .then(decisionAfter);
    this.#permissions.add(permission);
    return Promise.race([answered, noDecisionOnce(withdrawn)]).finally(() => {
      this.#permissions.delete(permission);
    });
  }

  settleBy(event: HookEvent): void {
    for (const permission of this.#permissions) {
      if (isLeftBehindBy(event, permission)) {
        this.#withdraw(permission);
      }
    }
  }

  settleEverythingOf(sessionIdentifier: string): void {
    for (const permission of this.#permissions) {
      if (permission.sessionIdentifier === sessionIdentifier) {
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

function isLeftBehindBy(event: HookEvent, permission: PendingPermission): boolean {
  if (event.sessionIdentifier !== permission.sessionIdentifier) {
    return false;
  }
  switch (event.name) {
    case "SubagentStop":
      return (
        permission.subagentIdentifier !== undefined &&
        event.subagentIdentifier === permission.subagentIdentifier
      );
    case "Interrupt":
      return permission.subagentIdentifier === undefined;
    case "SessionEnd":
      return true;
    default:
      return false;
  }
}
