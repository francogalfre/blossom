import {
  type HookDecision,
  type HookEvent,
  HookSessionTracker,
  type Host,
  type SessionStatus,
} from "@blossom/adapter";
import { claudeCodeAgent } from "../hook/agent.ts";
import type { TranscriptEnd } from "../transcript/end.ts";

interface WatchedTranscript {
  transcriptPath: string | undefined;
  hasReportedSinceTheLastCheck: boolean;
  isTheTranscriptUnreadable: boolean;
  transcriptSizeAtTheLastLook: number | undefined;
  endOfTheLastInterruption: number | undefined;
}

type RunAfter = (milliseconds: number, callback: () => void) => () => void;

type TranscriptLook = (
  sessionIdentifier: string,
  transcriptPath: string,
  sizeAtTheLastLook: number | undefined,
) => Promise<TranscriptEnd | undefined>;

export class SessionTracker {
  readonly #tracker: HookSessionTracker;
  readonly #transcripts = new Map<string, WatchedTranscript>();
  #isLooking = false;

  constructor(
    host: Host,
    agentIdentifier: string,
    processExists: (processIdentifier: number) => boolean,
    millisecondsACompletionWaits: number,
    runAfter: RunAfter,
  ) {
    this.#tracker = new HookSessionTracker(
      host,
      claudeCodeAgent(host, agentIdentifier),
      processExists,
      millisecondsACompletionWaits,
      runAfter,
    );
  }

  observe(event: HookEvent): void {
    this.#tracker.observe(event);
    this.#watchAfter(event);
  }

  decide(event: HookEvent, abandoned: AbortSignal): Promise<HookDecision | undefined> {
    const decision = this.#tracker.decide(event, abandoned);
    this.#watchAfter(event);
    return decision;
  }

  isTracking(sessionIdentifier: string): boolean {
    return this.#tracker.statusOf(sessionIdentifier) !== undefined;
  }

  folderOf(sessionIdentifier: string): string | undefined {
    return this.#tracker.folderOf(sessionIdentifier);
  }

  closeSessionsWhoseProcessIsGone(): void {
    this.#tracker.closeSessionsWhoseProcessIsGone();
  }

  async endTurnsTheUserInterrupted(look: TranscriptLook): Promise<void> {
    if (this.#isLooking) {
      return;
    }
    this.#isLooking = true;
    try {
      for (const sessionIdentifier of this.#transcripts.keys()) {
        await this.#lookAtTheEndOf(sessionIdentifier, look);
      }
    } finally {
      this.#isLooking = false;
    }
  }

  #watchAfter(event: HookEvent): void {
    if (this.#tracker.statusOf(event.sessionIdentifier) === undefined) {
      this.#transcripts.delete(event.sessionIdentifier);
      return;
    }
    const watched = this.#transcripts.get(event.sessionIdentifier);
    this.#transcripts.set(event.sessionIdentifier, {
      transcriptPath: event.transcriptPath ?? watched?.transcriptPath,
      hasReportedSinceTheLastCheck: true,
      isTheTranscriptUnreadable: false,
      transcriptSizeAtTheLastLook: watched?.transcriptSizeAtTheLastLook,
      endOfTheLastInterruption: watched?.endOfTheLastInterruption,
    });
  }

  async #lookAtTheEndOf(sessionIdentifier: string, look: TranscriptLook): Promise<void> {
    const watched = this.#transcripts.get(sessionIdentifier);
    const status = this.#tracker.statusOf(sessionIdentifier);
    if (status === undefined) {
      this.#transcripts.delete(sessionIdentifier);
      return;
    }
    if (
      watched?.transcriptPath === undefined ||
      watched.isTheTranscriptUnreadable ||
      !isUnderway(status)
    ) {
      return;
    }
    if (watched.hasReportedSinceTheLastCheck) {
      this.#transcripts.set(sessionIdentifier, { ...watched, hasReportedSinceTheLastCheck: false });
      return;
    }
    const end = await look(
      sessionIdentifier,
      watched.transcriptPath,
      watched.transcriptSizeAtTheLastLook,
    );
    if (
      this.#transcripts.get(sessionIdentifier) !== watched ||
      this.#tracker.statusOf(sessionIdentifier) === undefined
    ) {
      return;
    }
    if (end === undefined) {
      this.#transcripts.set(sessionIdentifier, { ...watched, isTheTranscriptUnreadable: true });
      return;
    }
    const isANewInterruption =
      end.endOfTheLastInterruption !== undefined &&
      end.endOfTheLastInterruption !== watched.endOfTheLastInterruption;
    this.#transcripts.set(sessionIdentifier, {
      ...watched,
      transcriptSizeAtTheLastLook: end.size,
      endOfTheLastInterruption: end.endOfTheLastInterruption ?? watched.endOfTheLastInterruption,
    });
    if (isANewInterruption) {
      this.#tracker.endTheTurn(sessionIdentifier);
    }
  }
}

function isUnderway(status: SessionStatus): boolean {
  return status === "working" || status === "requires_action";
}
