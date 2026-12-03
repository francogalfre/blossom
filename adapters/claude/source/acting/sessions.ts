import {
  type Approval,
  type HookDialect,
  type HookEvent,
  type HookSessionTracker,
  type NewSession,
  type Prompt,
  readHookEvent,
  SessionRefusal,
  type Sessions,
  type StopReason,
  type TurnCancellation,
} from "@blossom/adapter";
import { environmentOutsideASession } from "../process/environment.ts";
import { argumentsOf } from "./arguments.ts";
import { permissionFieldsOf, permissionResultOf } from "./permission.ts";
import { StreamProcess } from "./process.ts";
import { type HookFields, isTheEndOfATurn, StreamReading } from "./stream.ts";

export interface OwnedSessionsOptions {
  program: string;
  environment: NodeJS.ProcessEnv;
  patienceInMilliseconds: number;
  graceInMilliseconds: number;
  mostRunning: number;
}

export interface Connection {
  tracker: HookSessionTracker;
  isObserved: (sessionIdentifier: string) => boolean;
}

interface Turn {
  end: (stopReason: StopReason) => void;
  fail: (error: Error) => void;
}

interface Owned {
  folder: string;
  approval: Approval;
  reading: StreamReading;
  process: StreamProcess | undefined;
  turn: Turn | undefined;
  isInterrupted: boolean;
  isEnding: boolean;
}

const streamDialect: HookDialect = {
  isTranscriptRequired: false,
  readsAFailureFromTheResponse: false,
  answerOf: (decision) => decision,
};
const charactersThatStartACommand = new Set(["/", "!"]);

export class OwnedSessions implements Sessions {
  readonly #options: OwnedSessionsOptions;
  readonly #owned = new Map<string, Owned>();
  readonly #running = new Set<StreamProcess>();
  #connection: Connection | undefined;

  constructor(options: OwnedSessionsOptions) {
    this.#options = options;
  }

  connect(connection: Connection): void {
    this.#connection = connection;
  }

  folderOf(sessionIdentifier: string): string | undefined {
    return this.#owned.get(sessionIdentifier)?.folder;
  }

  async newSession(request: NewSession): Promise<string> {
    this.#connected();
    const sessionIdentifier = crypto.randomUUID();
    const owned: Owned = {
      folder: request.cwd,
      approval: request.approval,
      reading: new StreamReading(),
      process: undefined,
      turn: undefined,
      isInterrupted: false,
      isEnding: false,
    };
    await this.#launch(sessionIdentifier, owned, false);
    this.#owned.set(sessionIdentifier, owned);
    this.#observe(sessionIdentifier, owned, { hook_event_name: "UserPromptSubmit" });
    return sessionIdentifier;
  }

  async prompt(prompt: Prompt, cancellation: AbortSignal): Promise<StopReason> {
    const { sessionId, text } = prompt;
    const owned = this.#owned.get(sessionId);
    if (owned === undefined) {
      throw this.#connected().isObserved(sessionId)
        ? new SessionRefusal("held", "Another process of Claude Code holds this session")
        : new SessionRefusal("unknown", "Blossom did not start this session");
    }
    if (startsLikeACommand(text)) {
      throw new SessionRefusal("unable", "Claude Code would run this prompt as a command");
    }
    if (owned.turn !== undefined || owned.isEnding) {
      throw new Error("A prompt of Blossom is already waiting in this session");
    }
    const ended = Promise.withResolvers<StopReason>();
    ended.promise.catch(() => undefined);
    owned.turn = { end: ended.resolve, fail: ended.reject };
    const interrupt = (): void => this.#interrupt(owned);
    try {
      const streamProcess =
        owned.process?.isRunning === true
          ? owned.process
          : await this.#launch(sessionId, owned, true);
      if (cancellation.aborted) {
        return "cancelled";
      }
      owned.isInterrupted = false;
      cancellation.addEventListener("abort", interrupt, { once: true });
      this.#observe(sessionId, owned, { hook_event_name: "UserPromptSubmit", prompt: text });
      streamProcess.send({
        type: "user",
        session_id: sessionId,
        parent_tool_use_id: null,
        message: { role: "user", content: text },
      });
      return await ended.promise;
    } finally {
      cancellation.removeEventListener("abort", interrupt);
      owned.turn = undefined;
    }
  }

  cancelTurn(cancellation: TurnCancellation): Promise<void> {
    const owned = this.#owned.get(cancellation.sessionId);
    if (owned !== undefined && !cancellation.isPromptAborted) {
      this.#interrupt(owned);
    }
    return Promise.resolve();
  }

  async closeSession(sessionId: string): Promise<void> {
    const owned = this.#owned.get(sessionId);
    if (owned === undefined) {
      throw new SessionRefusal("unknown", "Blossom did not start this session");
    }
    await this.#end(owned);
    this.#owned.delete(sessionId);
    this.#observe(sessionId, owned, { hook_event_name: "SessionEnd" });
  }

  async stop(): Promise<void> {
    const owned = [...this.#owned];
    this.#owned.clear();
    await Promise.all(owned.map(([, each]) => this.#end(each)));
    for (const [sessionIdentifier, each] of owned) {
      this.#observe(sessionIdentifier, each, { hook_event_name: "SessionEnd" });
    }
  }

  async #launch(
    sessionIdentifier: string,
    owned: Owned,
    isResumed: boolean,
  ): Promise<StreamProcess> {
    if (this.#running.size >= this.#options.mostRunning) {
      throw new Error("As many sessions of Claude Code as Blossom runs at once already run");
    }
    const streamProcess = new StreamProcess(
      {
        program: this.#options.program,
        arguments: argumentsOf(sessionIdentifier, owned.approval, isResumed),
        folder: owned.folder,
        environment: environmentOutsideASession(this.#options.environment),
        patienceInMilliseconds: this.#options.patienceInMilliseconds,
      },
      {
        hear: (message) => this.#hear(sessionIdentifier, owned, message),
        decide: (request, withdrawn) => this.#decide(sessionIdentifier, owned, request, withdrawn),
      },
    );
    this.#running.add(streamProcess);
    owned.process = streamProcess;
    void streamProcess.exited.then(() => {
      this.#running.delete(streamProcess);
      this.#ended(sessionIdentifier, owned, streamProcess);
    });
    try {
      await streamProcess.ask({ subtype: "initialize" });
    } catch {
      await streamProcess.end(this.#options.graceInMilliseconds);
      throw new Error("Claude Code did not start");
    }
    return streamProcess;
  }

  #hear(sessionIdentifier: string, owned: Owned, message: Record<string, unknown>): void {
    const isCancelled = owned.isInterrupted || owned.isEnding;
    for (const fields of owned.reading.hookFieldsOf(message)) {
      const isAFailureOfTheCancel = isCancelled && fields.hook_event_name === "StopFailure";
      this.#observe(
        sessionIdentifier,
        owned,
        isAFailureOfTheCancel ? { hook_event_name: "Stop" } : fields,
      );
    }
    if (isTheEndOfATurn(message)) {
      owned.turn?.end(isCancelled ? "cancelled" : "end_turn");
    }
  }

  async #decide(
    sessionIdentifier: string,
    owned: Owned,
    request: Record<string, unknown>,
    withdrawn: AbortSignal,
  ): Promise<object> {
    const event = this.#eventOf(sessionIdentifier, owned, permissionFieldsOf(request));
    const decision =
      event === undefined ? undefined : await this.#connected().tracker.decide(event, withdrawn);
    return permissionResultOf(decision, request.input);
  }

  #ended(sessionIdentifier: string, owned: Owned, streamProcess: StreamProcess): void {
    if (owned.process !== streamProcess) {
      return;
    }
    owned.process = undefined;
    if (owned.turn === undefined) {
      return;
    }
    if (owned.isEnding || owned.isInterrupted) {
      owned.turn.end("cancelled");
      return;
    }
    this.#observe(sessionIdentifier, owned, { hook_event_name: "StopFailure" });
    owned.turn.fail(new Error("Claude Code ended during the turn"));
  }

  async #end(owned: Owned): Promise<void> {
    this.#interrupt(owned);
    owned.isEnding = true;
    await owned.process?.end(this.#options.graceInMilliseconds);
  }

  #interrupt(owned: Owned): void {
    if (owned.process?.isRunning === true && !owned.isInterrupted && !owned.isEnding) {
      owned.isInterrupted = true;
      owned.process.interrupt();
    }
  }

  #observe(sessionIdentifier: string, owned: Owned, fields: HookFields): void {
    const event = this.#eventOf(sessionIdentifier, owned, fields);
    if (event !== undefined) {
      this.#connected().tracker.observe(event);
    }
  }

  #eventOf(sessionIdentifier: string, owned: Owned, fields: HookFields): HookEvent | undefined {
    return readHookEvent(
      { session_id: sessionIdentifier, cwd: owned.folder, ...fields },
      undefined,
      undefined,
      undefined,
      streamDialect,
    );
  }

  #connected(): Connection {
    if (this.#connection === undefined) {
      throw new Error("The host has not introduced itself");
    }
    return this.#connection;
  }
}

function startsLikeACommand(text: string): boolean {
  const first = text.trimStart()[0];
  return first !== undefined && charactersThatStartACommand.has(first);
}
