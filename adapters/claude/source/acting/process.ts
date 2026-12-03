import { type ChildProcessByStdio, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { isRecord } from "@blossom/adapter";

export interface Launch {
  program: string;
  arguments: string[];
  folder: string;
  environment: NodeJS.ProcessEnv;
  patienceInMilliseconds: number;
}

export interface StreamListener {
  hear(message: Record<string, unknown>): void;
  decide(request: Record<string, unknown>, withdrawn: AbortSignal): Promise<object>;
}

interface Waiting {
  answer: (response: unknown) => void;
  refuse: () => void;
}

type Child = ChildProcessByStdio<Writable, Readable, null>;

export class StreamProcess {
  readonly exited: Promise<void>;
  readonly #child: Child;
  readonly #listener: StreamListener;
  readonly #patienceInMilliseconds: number;
  readonly #waiting = new Map<string, Waiting>();
  readonly #decisions = new Map<string, AbortController>();
  #isRunning = true;
  #askedCount = 0;

  constructor(launch: Launch, listener: StreamListener) {
    this.#listener = listener;
    this.#patienceInMilliseconds = launch.patienceInMilliseconds;
    this.#child = spawn(launch.program, launch.arguments, {
      cwd: launch.folder,
      env: launch.environment,
      stdio: ["pipe", "pipe", "ignore"],
    });
    const ended = Promise.withResolvers<void>();
    this.exited = ended.promise;
    const end = (): void => {
      if (this.#isRunning) {
        this.#isRunning = false;
        this.#abandonEverything();
        ended.resolve();
      }
    };
    this.#child.on("error", end);
    this.#child.on("close", end);
    this.#child.stdin.on("error", () => undefined);
    createInterface({ input: this.#child.stdout }).on("line", (line) => this.#hear(line));
  }

  get isRunning(): boolean {
    return this.#isRunning;
  }

  ask(request: object): Promise<unknown> {
    const requestIdentifier = this.#nextRequestIdentifier();
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.#waiting.delete(requestIdentifier);
        reject(new Error("Claude Code did not answer in time"));
      }, this.#patienceInMilliseconds);
      this.#waiting.set(requestIdentifier, {
        answer: (response) => {
          clearTimeout(timer);
          resolve(response);
        },
        refuse: () => {
          clearTimeout(timer);
          reject(new Error("Claude Code refused the request or ended"));
        },
      });
      this.send({ type: "control_request", request_id: requestIdentifier, request });
    });
  }

  send(message: object): void {
    if (this.#isRunning) {
      this.#child.stdin.write(`${JSON.stringify(message)}\n`);
    }
  }

  interrupt(): void {
    this.send({
      type: "control_request",
      request_id: this.#nextRequestIdentifier(),
      request: { subtype: "interrupt" },
    });
  }

  async end(graceInMilliseconds: number): Promise<void> {
    this.#child.stdin.end();
    const timer = setTimeout(() => this.#child.kill("SIGTERM"), graceInMilliseconds);
    await this.exited;
    clearTimeout(timer);
  }

  #hear(line: string): void {
    let message: unknown;
    try {
      message = JSON.parse(line);
    } catch {
      return;
    }
    if (!isRecord(message)) {
      return;
    }
    switch (message.type) {
      case "control_response":
        this.#answer(message.response);
        return;
      case "control_request":
        void this.#decide(message);
        return;
      case "control_cancel_request":
        this.#withdraw(message.request_id);
        return;
      default:
        this.#listener.hear(message);
    }
  }

  #answer(response: unknown): void {
    if (!isRecord(response) || typeof response.request_id !== "string") {
      return;
    }
    const waiting = this.#waiting.get(response.request_id);
    this.#waiting.delete(response.request_id);
    if (response.subtype === "success") {
      waiting?.answer(response.response);
    } else {
      waiting?.refuse();
    }
  }

  async #decide(message: Record<string, unknown>): Promise<void> {
    const { request_id: requestIdentifier, request } = message;
    if (typeof requestIdentifier !== "string") {
      return;
    }
    if (!isRecord(request) || request.subtype !== "can_use_tool") {
      this.#respond(requestIdentifier, { subtype: "error", error: "Not supported by Blossom" });
      return;
    }
    const withdrawal = new AbortController();
    this.#decisions.set(requestIdentifier, withdrawal);
    try {
      const response = await this.#listener.decide(request, withdrawal.signal);
      if (!withdrawal.signal.aborted) {
        this.#respond(requestIdentifier, { subtype: "success", response });
      }
    } catch {
      if (!withdrawal.signal.aborted) {
        this.#respond(requestIdentifier, { subtype: "error", error: "Blossom could not ask" });
      }
    } finally {
      this.#decisions.delete(requestIdentifier);
    }
  }

  #respond(requestIdentifier: string, response: object): void {
    this.send({
      type: "control_response",
      response: { request_id: requestIdentifier, ...response },
    });
  }

  #withdraw(requestIdentifier: unknown): void {
    if (typeof requestIdentifier === "string") {
      this.#decisions.get(requestIdentifier)?.abort();
    }
  }

  #abandonEverything(): void {
    const waiting = [...this.#waiting.values()];
    this.#waiting.clear();
    for (const each of waiting) {
      each.refuse();
    }
    for (const withdrawal of this.#decisions.values()) {
      withdrawal.abort();
    }
  }

  #nextRequestIdentifier(): string {
    this.#askedCount += 1;
    return `blossom-${this.#askedCount}`;
  }
}
