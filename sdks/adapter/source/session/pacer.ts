import type { Clock } from "../system/clock.ts";
import { textWithinLimit } from "../text/limits.ts";

const millisecondsBetweenOutputs = 250;

interface HeldOutput {
  text: string;
  cancel: () => void;
}

export class OutputPacer {
  readonly #clock: Clock;
  readonly #send: (sessionId: string, text: string) => void;
  readonly #lastSentAt = new Map<string, number>();
  readonly #held = new Map<string, HeldOutput>();

  constructor(clock: Clock, send: (sessionId: string, text: string) => void) {
    this.#clock = clock;
    this.#send = send;
  }

  report(sessionId: string, text: string): void {
    if (text === "") {
      return;
    }
    const held = this.#held.get(sessionId);
    if (held !== undefined) {
      held.text = textWithinLimit(held.text + text);
      return;
    }
    const lastSentAt = this.#lastSentAt.get(sessionId);
    const wait =
      lastSentAt === undefined ? 0 : lastSentAt + millisecondsBetweenOutputs - this.#clock.now();
    if (wait <= 0) {
      this.#sendNow(sessionId, textWithinLimit(text));
      return;
    }
    this.#held.set(sessionId, {
      text: textWithinLimit(text),
      cancel: this.#clock.runAfter(wait, () => {
        this.flush(sessionId);
      }),
    });
  }

  flush(sessionId: string): void {
    const held = this.#held.get(sessionId);
    if (held === undefined) {
      return;
    }
    held.cancel();
    this.#held.delete(sessionId);
    this.#sendNow(sessionId, held.text);
  }

  forget(sessionId: string): void {
    this.#held.get(sessionId)?.cancel();
    this.#held.delete(sessionId);
    this.#lastSentAt.delete(sessionId);
  }

  #sendNow(sessionId: string, text: string): void {
    this.#lastSentAt.set(sessionId, this.#clock.now());
    this.#send(sessionId, text);
  }
}
