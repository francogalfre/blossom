import { isRecord } from "@blossom/adapter";
import { type PermissionRule, permissionRulesOf } from "../acting/rules.ts";
import type { SessionLineage } from "../session/lineage.ts";
import type { OpencodeService } from "../session/service.ts";
import { identifierOrNothing } from "./payload.ts";
import type { Endpoint } from "./registration.ts";
import { eventsOf } from "./stream.ts";

const millisecondsARequestWaits = 5_000;
const millisecondsAnActionWaits = 10_000;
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
    const body = await this.#read(this.#address("/api/session/active"));
    return isRecord(body) && isRecord(body.data)
      ? Object.keys(body.data).slice(0, mostActiveSessionsRead)
      : [];
  }

  async describe(sessionIdentifier: string): Promise<SessionLineage | undefined> {
    const body = await this.#read(this.#address(pathOfSession(sessionIdentifier)));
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
      `${pathOfSession(sessionIdentifier)}/permission/${encodeURIComponent(requestIdentifier)}/reply`,
      { decision },
    );
  }

  replyToForm(
    sessionIdentifier: string,
    formIdentifier: string,
    answer: Record<string, string>,
  ): Promise<boolean> {
    return this.#post(
      `${pathOfSession(sessionIdentifier)}/form/${encodeURIComponent(formIdentifier)}/reply`,
      { answer },
    );
  }

  async rulesOfTheDefaultAgent(directory: string): Promise<PermissionRule[] | undefined> {
    const address = this.#address("/api/agent");
    address.searchParams.set("location[directory]", directory);
    const body = await this.#read(address, millisecondsAnActionWaits);
    if (!isRecord(body) || !Array.isArray(body.data)) {
      return undefined;
    }
    const agent = body.data.find(
      (candidate) =>
        isRecord(candidate) && candidate.mode !== "subagent" && candidate.hidden !== true,
    );
    return isRecord(agent) ? permissionRulesOf(agent.permissions) : undefined;
  }

  async createSession(
    directory: string,
    permissions: PermissionRule[],
  ): Promise<string | undefined> {
    const answer = await this.#send("POST", "/api/session", {
      location: { directory },
      permissions,
    });
    const session =
      isRecord(answer.body) && isRecord(answer.body.data) ? answer.body.data : undefined;
    return session === undefined ? undefined : identifierOrNothing(session.id);
  }

  async prompt(sessionIdentifier: string, text: string): Promise<number> {
    const answer = await this.#send("POST", `${pathOfSession(sessionIdentifier)}/prompt`, { text });
    return answer.status;
  }

  async interrupt(sessionIdentifier: string): Promise<number> {
    const answer = await this.#send(
      "POST",
      `${pathOfSession(sessionIdentifier)}/interrupt`,
      undefined,
    );
    return answer.status;
  }

  async archive(sessionIdentifier: string): Promise<number> {
    const answer = await this.#send("PATCH", pathOfSession(sessionIdentifier), { archived: true });
    return answer.status;
  }

  async #send(
    method: string,
    path: string,
    body: object | undefined,
  ): Promise<{ status: number; body: unknown }> {
    try {
      const response = await fetch(this.#address(path), {
        method,
        headers:
          body === undefined
            ? this.#authorization()
            : { ...this.#authorization(), "content-type": "application/json" },
        body: body === undefined ? undefined : JSON.stringify(body),
        redirect: "error",
        signal: AbortSignal.timeout(millisecondsAnActionWaits),
      });
      return { status: response.status, body: await response.json().catch(() => undefined) };
    } catch {
      return { status: 0, body: undefined };
    }
  }

  async #read(address: URL, milliseconds = millisecondsARequestWaits): Promise<unknown> {
    try {
      const response = await fetch(address, {
        headers: this.#authorization(),
        redirect: "error",
        signal: AbortSignal.timeout(milliseconds),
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

function pathOfSession(sessionIdentifier: string): string {
  return `/api/session/${encodeURIComponent(sessionIdentifier)}`;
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
