import type { Host } from "../host.ts";
import type { SessionTerminal } from "../protocol/session.ts";

export class SessionPlaces {
  readonly #host: Host;
  readonly #placed = new Map<string, string>();

  constructor(host: Host) {
    this.#host = host;
  }

  place(sessionId: string, terminal: SessionTerminal | undefined): void {
    if (terminal === undefined) {
      return;
    }
    const placed = JSON.stringify(terminal);
    if (this.#placed.get(sessionId) !== placed) {
      this.#placed.set(sessionId, placed);
      this.#host.placeSession?.(sessionId, terminal);
    }
  }

  forget(sessionId: string): void {
    this.#placed.delete(sessionId);
  }
}
