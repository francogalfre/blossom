import type { NewSessionRequest, PromptRequest, SessionTarget } from "../protocol/acting.ts";
import type { Message } from "../protocol/message.ts";
import type { StdioTransport } from "../transport/stdio.ts";
import { SessionRefusal, errorOf } from "./refusal.ts";
import type { Sessions } from "./sessions.ts";

export class Dispatcher {
  readonly #transport: Pick<StdioTransport, "send">;
  readonly #sessions: Sessions;
  readonly #prompts = new Map<string, AbortController>();

  constructor(transport: Pick<StdioTransport, "send">, sessions: Sessions) {
    this.#transport = transport;
    this.#sessions = sessions;
  }

  receive(message: Message): Promise<void> {
    switch (message.method) {
      case "session/new":
        return this.#answer(message.id, () => this.#start(message.params as NewSessionRequest));
      case "session/prompt":
        return this.#answer(message.id, () => this.#prompt(message.params as PromptRequest));
      case "session/close":
        return this.#answer(message.id, () => this.#close(message.params as SessionTarget));
      case "session/cancel":
        this.#prompts.get((message.params as SessionTarget).sessionId)?.abort();
        return Promise.resolve();
      default:
        return Promise.resolve();
    }
  }

  async #start(request: NewSessionRequest): Promise<unknown> {
    const newSession = this.#sessions.newSession?.bind(this.#sessions);
    if (newSession === undefined) {
      throw new SessionRefusal("unable", "This adapter starts no session");
    }
    return { sessionId: await newSession(request) };
  }

  async #prompt(request: PromptRequest): Promise<unknown> {
    const prompt = this.#sessions.prompt?.bind(this.#sessions);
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

  async #close(target: SessionTarget): Promise<unknown> {
    const closeSession = this.#sessions.closeSession?.bind(this.#sessions);
    if (closeSession === undefined) {
      throw new SessionRefusal("unable", "This adapter closes no session");
    }
    await closeSession(target.sessionId);
    return {};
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
