import {
  type Host,
  type PermissionOption,
  type PermissionOutcome,
  withEveryCharacterVisible,
} from "@blossom/adapter";
import type { QuestionOfAForm } from "../service/event.ts";
import type { OpencodeService } from "../session/service.ts";

type Ending = "answered" | "withdrawn" | "left";

interface PendingRequest {
  rootIdentifier: string;
  sessionIdentifier: string;
  withdrawal: AbortController;
}

const longestTitle = 16 * 1024;
const ellipsis = "…";

const allowOnce: PermissionOption = { optionId: "allow", name: "Allow", kind: "allow_once" };
const rejectOnce: PermissionOption = { optionId: "reject", name: "Reject", kind: "reject_once" };

export class PendingRequests {
  readonly #host: Host;
  readonly #service: OpencodeService;
  readonly #requests = new Map<string, PendingRequest>();

  constructor(host: Host, service: OpencodeService) {
    this.#host = host;
    this.#service = service;
  }

  get count(): number {
    return this.#requests.size;
  }

  askPermission(
    rootIdentifier: string,
    sessionIdentifier: string,
    requestIdentifier: string,
    title: string,
  ): Promise<Ending> {
    const request = { rootIdentifier, sessionIdentifier };
    return this.#raise(`permission ${requestIdentifier}`, request, (withdrawal) =>
      this.#host
        .requestPermission(
          {
            sessionId: rootIdentifier,
            toolCall: {
              toolCallId: requestIdentifier,
              title: shortened(withEveryCharacterVisible(title)),
            },
            options: [allowOnce, rejectOnce],
          },
          withdrawal,
        )
        .then(async (outcome) => {
          const decision = decisionOf(outcome);
          if (decision === undefined) {
            return false;
          }
          return await this.#service.replyToPermission(
            sessionIdentifier,
            requestIdentifier,
            decision,
          );
        }),
    );
  }

  askQuestion(
    rootIdentifier: string,
    sessionIdentifier: string,
    formIdentifier: string,
    question: QuestionOfAForm,
  ): Promise<Ending> {
    const request = { rootIdentifier, sessionIdentifier };
    return this.#raise(`form ${formIdentifier}`, request, (withdrawal) =>
      this.#host
        .askQuestion(
          {
            sessionId: rootIdentifier,
            question: question.text,
            options: question.options.map((option) => ({
              optionId: option.value,
              name: option.label,
            })),
          },
          withdrawal,
        )
        .then(async (outcome) => {
          if (outcome.outcome !== "selected") {
            return false;
          }
          return await this.#service.replyToForm(sessionIdentifier, formIdentifier, {
            [question.key]: outcome.optionId,
          });
        }),
    );
  }

  settlePermission(requestIdentifier: string): void {
    this.#withdraw(`permission ${requestIdentifier}`);
  }

  settleForm(formIdentifier: string): void {
    this.#withdraw(`form ${formIdentifier}`);
  }

  settleEverythingOf(sessionIdentifier: string): void {
    for (const [key, request] of this.#requests) {
      if (
        request.rootIdentifier === sessionIdentifier ||
        request.sessionIdentifier === sessionIdentifier
      ) {
        this.#withdraw(key);
      }
    }
  }

  async #raise(
    key: string,
    owners: { rootIdentifier: string; sessionIdentifier: string },
    ask: (withdrawal: AbortSignal) => Promise<boolean>,
  ): Promise<Ending> {
    this.#withdraw(key);
    const request: PendingRequest = { ...owners, withdrawal: new AbortController() };
    this.#requests.set(key, request);
    const isAnswered = await ask(request.withdrawal.signal);
    if (this.#requests.get(key) === request) {
      this.#requests.delete(key);
    }
    if (request.withdrawal.signal.aborted) {
      return "withdrawn";
    }
    return isAnswered ? "answered" : "left";
  }

  #withdraw(key: string): void {
    const request = this.#requests.get(key);
    if (request !== undefined) {
      this.#requests.delete(key);
      request.withdrawal.abort();
    }
  }
}

function decisionOf(outcome: PermissionOutcome): "once" | "reject" | undefined {
  if (outcome.outcome !== "selected") {
    return undefined;
  }
  switch (outcome.optionId) {
    case allowOnce.optionId:
      return "once";
    case rejectOnce.optionId:
      return "reject";
    default:
      return undefined;
  }
}

function shortened(title: string): string {
  if (title.length <= longestTitle) {
    return title;
  }
  const end = longestTitle - 1;
  const lastKept = title.charCodeAt(end - 1);
  const isHalfOfAPair = lastKept >= 0xd8_00 && lastKept <= 0xdb_ff;
  return `${title.slice(0, isHalfOfAPair ? end - 1 : end)}${ellipsis}`;
}
