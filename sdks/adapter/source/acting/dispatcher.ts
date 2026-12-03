import type { Handlers } from "../handlers.ts";
import type { NewSessionRequest, PromptRequest, SessionTarget } from "../protocol/acting.ts";
import type { SessionChanges } from "../protocol/changes.ts";
import type { LimitsReading } from "../protocol/limits.ts";
import type { Message } from "../protocol/message.ts";
import type { StdioTransport } from "../transport/stdio.ts";
import { SessionRefusal, errorOf } from "./refusal.ts";
import { isRecord } from "../value/record.ts";

export class Dispatcher {
  readonly #transport: Pick<StdioTransport, "send">;
  readonly #handlers: Handlers;
  readonly #report: (problem: string) => void;
  readonly #prompts = new Map<string, AbortController>();

  constructor(
    transport: Pick<StdioTransport, "send">,
    handlers: Handlers,
    report: (problem: string) => void,
  ) {
    this.#transport = transport;
    this.#handlers = handlers;
    this.#report = report;
  }

  receive(message: Message): Promise<void> {
    switch (message.method) {
      case "session/new":
        return this.#answer(message.id, () => this.#start(message.params as NewSessionRequest));
      case "session/prompt":
        return this.#answer(message.id, () => this.#prompt(message.params as PromptRequest));
      case "session/close":
        return this.#answer(message.id, () => this.#close(message.params as SessionTarget));
      case "limits/read":
        return this.#answer(message.id, () => this.#readLimits(message.params));
      case "changes/read":
        return this.#answer(message.id, () => this.#readChanges(message.params));
      case "session/cancel":
        return this.#cancel(message.params as SessionTarget);
      default:
        return Promise.resolve();
    }
  }

  async #start(request: NewSessionRequest): Promise<unknown> {
    const newSession = this.#handlers.newSession?.bind(this.#handlers);
    if (newSession === undefined) {
      throw new SessionRefusal("unable", "This adapter starts no session");
    }
    return { sessionId: await newSession(request) };
  }

  async #prompt(request: PromptRequest): Promise<unknown> {
    const prompt = this.#handlers.prompt?.bind(this.#handlers);
    if (prompt === undefined) {
      throw new SessionRefusal("unable", "This adapter takes no prompt");
    }
    const { sessionId } = request;
    const text = request.prompt
      .filter((block) => block.type === "text")
      .map((block) => block.text)
      .join("\n");
    const cancellation = new AbortController();
    this.#prompts.set(sessionId, cancellation);
    try {
      return { stopReason: await prompt({ sessionId, text }, cancellation.signal) };
    } finally {
      if (this.#prompts.get(sessionId) === cancellation) {
        this.#prompts.delete(sessionId);
      }
    }
  }

  async #cancel(target: SessionTarget): Promise<void> {
    const { sessionId } = target;
    const prompt = this.#prompts.get(sessionId);
    prompt?.abort();
    const cancelTurn = this.#handlers.cancelTurn?.bind(this.#handlers);
    if (cancelTurn === undefined) {
      return;
    }
    try {
      await cancelTurn({ sessionId, isPromptAborted: prompt !== undefined });
    } catch (thrown) {
      this.#report(`the turn of ${sessionId} could not be cancelled. ${String(thrown)}`);
    }
  }

  async #close(target: SessionTarget): Promise<unknown> {
    const closeSession = this.#handlers.closeSession?.bind(this.#handlers);
    if (closeSession === undefined) {
      throw new SessionRefusal("unable", "This adapter closes no session");
    }
    await closeSession(target.sessionId);
    return {};
  }

  async #readLimits(params: unknown): Promise<LimitsReading> {
    const readLimits = this.#handlers.readLimits;
    const agentId = isRecord(params) && typeof params.agentId === "string" ? params.agentId : "";
    if (readLimits === undefined) {
      return { status: "unavailable" };
    }
    return readLimits(agentId).catch((): LimitsReading => ({ status: "failed" }));
  }

  async #readChanges(params: unknown): Promise<{ changes?: SessionChanges }> {
    const readChanges = this.#handlers.readChanges?.bind(this.#handlers);
    if (readChanges === undefined || !isRecord(params) || typeof params.sessionId !== "string") {
      return {};
    }
    const since = typeof params.since === "number" ? params.since : undefined;
    const changes = await readChanges({
      sessionId: params.sessionId,
      ...(since === undefined ? {} : { since }),
    }).catch(() => undefined);
    return changes === undefined ? {} : { changes };
  }

  async #answer(id: number | undefined, work: () => Promise<unknown>): Promise<void> {
    if (id === undefined) {
      return;
    }
    try {
      this.#transport.send({ jsonrpc: "2.0", id, result: await work() });
    } catch (thrown) {
      this.#transport.send({ jsonrpc: "2.0", id, error: errorOf(thrown) });
    }
  }
}
