import { isRecord } from "@blossom/adapter";
import type { SessionLineage } from "../session/lineage.ts";
import type { OpencodeService } from "../session/service.ts";
import type { Endpoint } from "./registration.ts";
import { eventsOf } from "./stream.ts";

const millisecondsARequestWaits = 5_000;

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
    const response = await fetch(address, {
      headers: { ...this.#authorization(), accept: "text/event-stream" },
      redirect: "error",
      signal: ended,
    });
    if (!response.ok || response.body === null) {
      await response.body?.cancel();
      throw new Error(`the service answered ${response.status} to the stream of events`);
    }
    return eventsOf(response.body);
  }

  async describe(sessionIdentifier: string): Promise<SessionLineage | undefined> {
    const response = await this.#send(
      "GET",
      `/api/session/${encodeURIComponent(sessionIdentifier)}`,
    );
    const body: unknown = response?.ok ? await response.json().catch(() => undefined) : undefined;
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

  async replyToPermission(
    sessionIdentifier: string,
    requestIdentifier: string,
    decision: "once" | "reject",
  ): Promise<void> {
    await this.#send(
      "POST",
      `/api/session/${encodeURIComponent(sessionIdentifier)}/permission/${encodeURIComponent(requestIdentifier)}/reply`,
      { decision },
    );
  }

  async replyToForm(
    sessionIdentifier: string,
    formIdentifier: string,
    answer: Record<string, string>,
  ): Promise<void> {
    await this.#send(
      "POST",
      `/api/session/${encodeURIComponent(sessionIdentifier)}/form/${encodeURIComponent(formIdentifier)}/reply`,
      { answer },
    );
  }

  async #send(method: string, path: string, body?: object): Promise<Response | undefined> {
    try {
      const response = await fetch(this.#address(path), {
        method,
        headers: {
          ...this.#authorization(),
          ...(body === undefined ? {} : { "content-type": "application/json" }),
        },
        body: body === undefined ? undefined : JSON.stringify(body),
        redirect: "error",
        signal: AbortSignal.timeout(millisecondsARequestWaits),
      });
      if (method !== "GET") {
        await response.body?.cancel();
      }
      return response;
    } catch {
      return undefined;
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
