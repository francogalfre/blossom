import { isRecord } from "@blossom/adapter";
import type { SessionLineage } from "../session/lineage.ts";
import type { OpencodeService } from "../session/service.ts";
import type { Endpoint } from "./registration.ts";
import { eventsOf } from "./stream.ts";

const millisecondsARequestWaits = 5_000;
const longestSilenceInMilliseconds = 45_000;
const mostActiveSessionsRead = 256;

export class ServiceClient implements OpencodeService {
  readonly #endpoint: Endpoint;

  constructor(endpoint: Endpoint) {
    this.#endpoint = endpoint;
  }

  async subscribe(types: readonly string[], ended: AbortSignal): Promise<AsyncGenerator<unknown>> {
    const address = this.#address("/api/event");
    for (const type of types) {
      address.searchParams.append("types", type);
    }
    const unanswered = new AbortController();
    const silent = new AbortController();
    const giveUp = setTimeout(() => unanswered.abort(), millisecondsARequestWaits);
    const response = await fetch(address, {
      headers: { ...this.#authorization(), accept: "text/event-stream" },
      redirect: "error",
      signal: AbortSignal.any([ended, unanswered.signal, silent.signal]),
    }).finally(() => clearTimeout(giveUp));
    if (!response.ok || response.body === null) {
      await response.body?.cancel();
      throw new Error(`the service answered ${response.status} to the stream of events`);
    }
    return eventsOf(response.body.pipeThrough(abortedAfterSilence(silent, ended)));
  }

  async activeSessions(): Promise<string[]> {
    const body = await this.#read("/api/session/active");
    return isRecord(body) && isRecord(body.data)
      ? Object.keys(body.data).slice(0, mostActiveSessionsRead)
      : [];
  }

  async describe(sessionIdentifier: string): Promise<SessionLineage | undefined> {
    const body = await this.#read(`/api/session/${encodeURIComponent(sessionIdentifier)}`);
    const session = isRecord(body) && isRecord(body.data) ? body.data : undefined;
    if (session === undefined) {
      return undefined;
    }
    return {
      parentIdentifier: typeof session.parentID === "string" ? session.parentID : undefined,
      directory:
        isRecord(session.location) && typeof session.location.directory === "string"
          ? session.location.directory
          : undefined,
    };
  }

  replyToPermission(
    sessionIdentifier: string,
    requestIdentifier: string,
    decision: "once" | "reject",
  ): Promise<boolean> {
    return this.#post(
      `/api/session/${encodeURIComponent(sessionIdentifier)}/permission/${encodeURIComponent(requestIdentifier)}/reply`,
      { decision },
    );
  }

  replyToForm(
    sessionIdentifier: string,
    formIdentifier: string,
    answer: Record<string, string>,
  ): Promise<boolean> {
    return this.#post(
      `/api/session/${encodeURIComponent(sessionIdentifier)}/form/${encodeURIComponent(formIdentifier)}/reply`,
      { answer },
    );
  }

  async #read(path: string): Promise<unknown> {
    try {
      const response = await fetch(this.#address(path), {
        headers: this.#authorization(),
        redirect: "error",
        signal: AbortSignal.timeout(millisecondsARequestWaits),
      });
      if (!response.ok) {
        await response.body?.cancel();
        return undefined;
      }
      return await response.json();
    } catch {
      return undefined;
    }
  }

  async #post(path: string, body: object): Promise<boolean> {
    try {
      const response = await fetch(this.#address(path), {
        method: "POST",
        headers: { ...this.#authorization(), "content-type": "application/json" },
        body: JSON.stringify(body),
        redirect: "error",
        signal: AbortSignal.timeout(millisecondsARequestWaits),
      });
      await response.body?.cancel();
      return response.ok;
    } catch {
      return false;
    }
  }

  #address(path: string): URL {
    return new URL(path, this.#endpoint.url);
  }

  #authorization(): Record<string, string> {
    return this.#endpoint.authorization === undefined
      ? {}
      : { authorization: this.#endpoint.authorization };
  }
}

function abortedAfterSilence(
  silent: AbortController,
  ended: AbortSignal,
): TransformStream<Uint8Array, Uint8Array> {
  let timer = setTimeout(() => silent.abort(), longestSilenceInMilliseconds);
  ended.addEventListener("abort", () => clearTimeout(timer), { once: true });
  return new TransformStream({
    transform(chunk, controller) {
      clearTimeout(timer);
      timer = setTimeout(() => silent.abort(), longestSilenceInMilliseconds);
      controller.enqueue(chunk);
    },
    flush() {
      clearTimeout(timer);
    },
  });
}
